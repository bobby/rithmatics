#!/usr/bin/env python3
"""Build/verify a local ARM64 macOS development app. No accounts, notarization or deployment."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import zipfile

ROOT=Path(__file__).resolve().parent.parent
TEMPLATE_SHA256='88df5e2e6fee99088699be66e6d42e4da4fb0c5619d054297d755a49558a4792'
PRESET='macOS ARM64 local demo'
PROFILE='Rithmatics Local Demo'
FIXED=['project.godot','main.tscn','icon.svg','icon.svg.import','rithmatics.gdextension.uid']

def sha(path):
    h=hashlib.sha256()
    with Path(path).open('rb')as f:
        for block in iter(lambda:f.read(1048576),b''):h.update(block)
    return h.hexdigest()

def clean_environment():
    return {k:v for k,v in os.environ.items() if not k.startswith(('RITHMATICS_','TYPESAFE_','SUBQ_','JEV_','GODOT_','DYLD_')) and not k.endswith(('_API_KEY','_TOKEN','_PASSWORD','_SECRET'))}

def run(command,log,environment,timeout=300,cwd=None):
    try:
        result=subprocess.run([str(v)for v in command],cwd=cwd or ROOT,env=environment,capture_output=True,text=True,timeout=timeout)
    except subprocess.TimeoutExpired as error:
        captured=(error.stdout or b'')+(error.stderr or b'')
        Path(log).write_text(captured.decode(errors='replace') if isinstance(captured,bytes) else captured)
        raise RuntimeError(f'Command timed out; inspect {log}') from None
    output=result.stdout+result.stderr;Path(log).write_text(output)
    if result.returncode or re.search(r'(?:SCRIPT ERROR|ERROR):',output):raise RuntimeError(f'Command failed; inspect {log}')
    return output

def macho_sections(raw):
    """ARM64 thin header plus file-backed section identities, unaffected by ad-hoc signing."""
    if len(raw)<32 or struct.unpack_from('<II',raw)!=(0xfeedfacf,0x100000c):raise ValueError('Expected thin ARM64 Mach-O')
    count,size=struct.unpack_from('<II',raw,16)
    if not 0<count<=4096 or 32+size>len(raw):raise ValueError('Invalid Mach-O load commands')
    offset=32;sections=[]
    for _ in range(count):
        if offset+8>32+size:raise ValueError('Truncated Mach-O command')
        command,length=struct.unpack_from('<II',raw,offset)
        if length<8 or offset+length>32+size:raise ValueError('Invalid Mach-O command size')
        if command==0x19:
            if length<72:raise ValueError('Truncated segment')
            section_count=struct.unpack_from('<I',raw,offset+64)[0]
            if 72+80*section_count>length:raise ValueError('Invalid section count')
            for index in range(section_count):
                pos=offset+72+80*index
                name=raw[pos:pos+16].split(b'\0',1)[0].decode('ascii')
                segment=raw[pos+16:pos+32].split(b'\0',1)[0].decode('ascii')
                extent=struct.unpack_from('<Q',raw,pos+40)[0];start=struct.unpack_from('<I',raw,pos+48)[0]
                kind=struct.unpack_from('<I',raw,pos+64)[0]&255
                if kind in (1,12,18):continue # zero-fill, no file payload
                if start+extent>len(raw):raise ValueError('Section outside file')
                sections.append({'segment':segment,'section':name,'bytes':extent,'sha256':hashlib.sha256(raw[start:start+extent]).hexdigest()})
        offset+=length
    if offset!=32+size or not any(s['section']=='__text' for s in sections):raise ValueError('Missing code section or malformed command table')
    return sections

def tracked_scripts():
    raw=subprocess.check_output(['git','ls-files','-z','--','godot/scripts'],cwd=ROOT)
    paths=[]
    for value in raw.split(b'\0'):
        if not value:continue
        path=Path(os.fsdecode(value)).relative_to('godot')
        if path.parent!=Path('scripts') or path.suffix not in ('.gd','.uid'):raise ValueError('Unexpected tracked script resource')
        paths.append(path)
    return paths

def stage_project(project,extension):
    project.mkdir()
    for name in FIXED:
        source=ROOT/'godot'/name
        if source.is_symlink() or not source.is_file():raise ValueError('Unexpected fixed source resource')
        shutil.copy2(source,project/name)
    (project/'scripts').mkdir()
    if (ROOT/'godot/scripts').is_symlink():raise ValueError('Symlinked script directory')
    for relative in tracked_scripts():
        source=ROOT/'godot'/relative
        if source.is_symlink() or not source.is_file():raise ValueError('Unexpected tracked script')
        shutil.copy2(source,project/relative)
    # Separate package saves from the source-project user profile. No editor/vendor plugin.
    text=(project/'project.godot').read_text()
    text=text.replace('[application]','[application]\nconfig/use_custom_user_dir=true\nconfig/custom_user_dir_name="'+PROFILE+'"',1)
    text=text.replace('config/name="Rithmatics — Chalk laboratory"','config/name="'+PROFILE+'"')
    text=re.sub(r'\[editor_plugins\][^\[]*','',text)
    text=text.replace('run/main_scene="res://main.tscn"','run/main_scene="res://package_entry.tscn"')
    (project/'project.godot').write_text(text)
    shutil.copy2(ROOT/'tools/macos_package_entry.gd',project/'package_entry.gd')
    (project/'package_entry.tscn').write_text('[gd_scene load_steps=2 format=3]\n[ext_resource type="Script" path="res://package_entry.gd" id="1"]\n[node name="LocalPackage" type="Node"]\nscript = ExtResource("1")\n')
    (project/'rithmatics.gdextension').write_text('''[configuration]
entry_symbol="gdext_rust_init"
compatibility_minimum="4.6"
reloadable=false
[libraries]
macos.debug.arm64="res://bin/libengine_adapter.dylib"
macos.release.arm64="res://bin/libengine_adapter.dylib"
''')
    (project/'bin').mkdir();shutil.copy2(extension,project/'bin/libengine_adapter.dylib')
    (project/'.godot').mkdir();(project/'.godot/extension_list.cfg').write_text('res://rithmatics.gdextension\n')

def derive_template(template,output,environment):
    if sha(template)!=TEMPLATE_SHA256:raise ValueError('Expected pinned official Godot4.7.2 macos.zip')
    source=output/'godot_macos_debug.universal';thin=output/'godot_macos_debug.arm64'
    with zipfile.ZipFile(template)as z:source.write_bytes(z.read('macos_template.app/Contents/MacOS/godot_macos_debug.universal'))
    run(['/usr/bin/lipo',source,'-thin','arm64','-output',thin],output/'thin-template.log',environment)
    sections=macho_sections(thin.read_bytes());derived=output/'macos-arm64.zip'
    with zipfile.ZipFile(template)as src,zipfile.ZipFile(derived,'x',zipfile.ZIP_DEFLATED)as dest:
        for entry in src.infolist():
            if '/MacOS/' in entry.filename and not entry.is_dir():continue
            dest.writestr(entry,src.read(entry.filename))
        info=zipfile.ZipInfo('macos_template.app/Contents/MacOS/godot_macos_debug.arm64');info.external_attr=0o100755<<16
        dest.writestr(info,thin.read_bytes())
    return derived,sections

def build_native(output,environment):
    data=run(['cargo','build','--locked','--release','--target','aarch64-apple-darwin','--message-format=json','-p','engine_adapter','-p','ai_worker'],output/'native-build.log',environment,timeout=900)
    found={}
    for line in data.splitlines():
        try:row=json.loads(line)
        except ValueError:continue
        if row.get('reason')!='compiler-artifact':continue
        if row['target']['name']=='engine_adapter':
            for name in row['filenames']:
                if name.endswith('.dylib'):found['extension']=Path(name)
        if row['target']['name']=='ai_worker' and row.get('executable'):found['worker']=Path(row['executable'])
    if set(found)!=set(['extension','worker']):raise ValueError('Missing pinned host artifacts')
    for p in found.values():macho_sections(p.read_bytes())
    return found

def rust_notices(output,environment):
    raw=run(['cargo','metadata','--format-version','1','--locked','--filter-platform','aarch64-apple-darwin'],output/'cargo-metadata.log',environment)
    data=json.loads(raw);packages={p['id']:p for p in data['packages']};nodes={n['id']:n for n in data['resolve']['nodes']}
    pending=[key for key,p in packages.items()if p['name']in ('engine_adapter','ai_worker')];seen=set();records=[];texts=[]
    while pending:
        key=pending.pop()
        if key in seen:continue
        seen.add(key);package=packages[key]
        for dep in nodes[key]['deps']:
            if any(k['kind']!='dev' for k in dep['dep_kinds']):pending.append(dep['pkg'])
        if package['source'] is None:continue # Own workspace licensing is not assigned by this tool.
        directory=Path(package['manifest_path']).parent
        files={p for pattern in ['LICENSE*','LICENCE*','COPYING*','NOTICE*','COPYRIGHT*']for p in directory.glob(pattern)if p.is_file() and not p.is_symlink()}
        if package.get('license_file'):
            specified=Path(package['license_file'])
            if not specified.is_absolute():specified=directory/specified
            if specified.is_file() and not specified.is_symlink():files.add(specified)
        heading=package['name']+' '+package['version']+' — '+str(package.get('license'))
        records.append(heading)
        for path in sorted(files):
            if path.stat().st_size>1048576:raise ValueError('Unexpected license file size')
            texts.append(heading+' / '+path.name+'\n'+path.read_text(errors='replace'))
    return 'Declared package licenses (normal/build dependency graph):\n'+'\n'.join(sorted(records))+'\n\n'+'\n\n'.join(texts)

def dependencies(path,output,environment):
    text=run(['/usr/bin/otool','-L',path],output,environment)
    rows=[line.strip().split(' (',1)[0]for line in text.splitlines()[1:]]
    # First LC_ID_DYLIB entry is an identity, not a dependency.
    if path.suffix=='.dylib':rows=rows[1:]
    if not rows or any(not p.startswith(('/usr/lib/','/System/Library/'))for p in rows):raise ValueError('Non-system runtime dependency')
    return rows

def inspect_bundle(app,engine_sections,extension_sections,output,environment):
    info=plistlib.loads((app/'Contents/Info.plist').read_bytes());exe=app/'Contents/MacOS'/info['CFBundleExecutable']
    libs=list((app/'Contents/Frameworks').rglob('libengine_adapter.dylib'))
    if len(libs)!=1:raise ValueError('Missing or ambiguous packaged extension')
    if macho_sections(exe.read_bytes())!=engine_sections or macho_sections(libs[0].read_bytes())!=extension_sections:raise ValueError('Packaged code/data sections differ from pinned template/build')
    if info['CFBundleIdentifier']!='org.rithmatics.localdemo':raise ValueError('Unexpected bundle identity')
    if not os.access(exe,os.X_OK):raise ValueError('Main executable lost permissions')
    for p in app.rglob('*'):
        if p.is_symlink():raise ValueError('Unexpected bundle symlink')
        if any(part.startswith('.env')for part in p.parts)or p.suffix in ('.key','.keystore','.so','.dll')or p.name=='export_credentials.cfg':raise ValueError('Private or foreign artifact in bundle')
    run(['/usr/bin/codesign','--verify','--deep','--strict',app],output/'verify-signature.log',environment)
    signing=run(['/usr/bin/codesign','-dvvv',app],output/'signature.log',environment)
    if 'Signature=adhoc'not in signing:raise ValueError('Expected ad-hoc signature without account identity')
    deps={}
    for name,path in [('engine',exe),('extension',libs[0])]:deps[name]=dependencies(path,output/(name+'-dependencies.log'),environment)
    return exe,{'bundle_id':info['CFBundleIdentifier'],'engine_sha256':sha(exe),'extension_sha256':sha(libs[0]),'dependencies':deps,'signature':'adhoc','notarized':False}

def runtime_check(exe,output,environment,rendered=False):
    # No --path/source project; exported executable must find its own embedded resources.
    out=run([exe,'--headless','--xr-mode','off','--','--smoke',f'--smoke-save={output/"progression.json"}'],output/'smoke.log',environment,timeout=90,cwd=output)
    for marker in ['RITHMATICS_SMOKE_OK','RITHMATICS_PROGRESSION_OK','RITHMATICS_CAMPAIGN_DIALOGUE_OK','RITHMATICS_RIVAL_CONVERSATION_OK']:
        if marker not in out:raise ValueError('Exported smoke did not complete')
    snapshots={}
    for prefix,path in [('RITHMATICS_RESTART_EXPECTED ',output/'progression.json'),('RITHMATICS_CAMPAIGN_EXPECTED ',output/'progression.json.campaign.json'),('RITHMATICS_CONVERSATION_EXPECTED ',output/'progression.json.conversation.json')]:
        rows=[line[len(prefix):]for line in out.splitlines()if line.startswith(prefix)]
        if len(rows)!=1:raise ValueError('Missing unique exported restart baseline')
        expected=json.loads(rows[0]);before=sha(path)
        restored=run([exe,'--headless','--',f'--package-reopen={path}'],output/(path.name+'-reopen.log'),environment,cwd=output,timeout=30)
        values=[json.loads(line.removeprefix('RITHMATICS_REOPEN_OK '))for line in restored.splitlines()if line.startswith('RITHMATICS_REOPEN_OK ')]
        if values!=[expected]or sha(path)!=before:raise ValueError('Exported restore differs or rewrites history')
        snapshots[path.name]={'snapshot_sha256':hashlib.sha256(json.dumps(expected,sort_keys=True,separators=(',',':')).encode()).hexdigest(),'save_sha256':before}
    if rendered:
        import record_walkthrough
        directory=output/'walkthrough';directory.mkdir()
        text=run([exe,'--xr-mode','off','--fixed-fps','30','--','--walkthrough',f'--walkthrough-output={directory}'],output/'walkthrough.log',environment,timeout=90,cwd=output)
        rows=[json.loads(line[len(record_walkthrough.MARKER):])for line in text.splitlines()if line.startswith(record_walkthrough.MARKER)]
        if len(rows)!=1:raise ValueError('Missing graphical walkthrough evidence')
        record_walkthrough.validate_report(rows[0])
        images=sorted(directory.glob('*.png'))
        if len(images)!=16:raise ValueError('Missing rendered walkthrough frames')
        snapshots['rendered_walkthrough']={'stages':16,'frames':{p.name:sha(p)for p in images}}
    return snapshots

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--godot',default='/opt/homebrew/bin/godot');parser.add_argument('--template',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--rendered-walkthrough',action='store_true',help='open the isolated scripted demo and capture16 native frames');args=parser.parse_args()
    if sys.platform!='darwin' or os.uname().machine!='arm64':parser.error('Build on an Apple Silicon Mac')
    template=args.template.resolve(strict=True)
    if sha(template)!=TEMPLATE_SHA256:parser.error('Template checksum mismatch')
    environment=clean_environment();output=args.output.resolve()
    if ROOT in output.parents and ROOT/'build'not in output.parents:parser.error('Repository output must be under build/')
    output.mkdir(parents=True,exist_ok=False)
    version=run([args.godot,'--version'],output/'godot-version.log',environment).strip()
    if not version.startswith('4.7.2.stable.'):raise ValueError('Pinned Godot4.7.2 required')
    source=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True).strip())
    build_info={'source_commit':source,'source_dirty':dirty,'version':'0.1.0','target':'aarch64-apple-darwin','godot':version,'rust_profile':'release','engine_profile':'debug'}
    built=build_native(output,environment);project=output/'project';stage_project(project,built['extension'])
    (project/'build_info.json').write_text(json.dumps(build_info,indent=2)+'\n')
    library=project/'bin/libengine_adapter.dylib'
    run(['/usr/bin/install_name_tool','-id','@rpath/libengine_adapter.dylib',library],output/'library-id.log',environment)
    run(['/usr/bin/codesign','--force','--sign','-','--timestamp=none',library],output/'sign-staged-library.log',environment)
    ext_sections=macho_sections(library.read_bytes());derived,engine_sections=derive_template(template,output,environment)
    preset=(ROOT/'tools/macos_export_presets.cfg').read_text().replace('custom_template/debug=""','custom_template/debug='+json.dumps(str(derived)))
    (project/'export_presets.cfg').write_text(preset)
    run([args.godot,'--headless','--path',project,'--editor','--import','--quit'],output/'import.log',environment)
    payload=output/'Rithmatics Local Demo';payload.mkdir();app=payload/'Rithmatics.app'
    run([args.godot,'--headless','--path',project,'--export-debug',PRESET,app],output/'export.log',environment)
    # The app must work when moved without its surrounding ZIP folder.
    worker=app/'Contents/Helpers/rithmatics-ai-worker';worker.parent.mkdir()
    shutil.copy2(built['worker'],worker)
    run(['/usr/bin/codesign','--force','--sign','-','--timestamp=none',worker],output/'sign-worker.log',environment)
    dependencies(worker,output/'worker-dependencies.log',environment)
    run(['/usr/bin/codesign','--force','--sign','-','--timestamp=none',app],output/'sign-app-with-worker.log',environment)
    exe,inspection=inspect_bundle(app,engine_sections,ext_sections,output,environment)
    info_path=output/'package-info.json'
    run([exe,'--headless','--',f'--package-info={info_path}'],output/'package-info.log',environment,timeout=30,cwd=output)
    package_info=json.loads(info_path.read_text())
    if package_info['project_name']!=PROFILE or Path(package_info['user_data_dir']).name!=PROFILE or not package_info['debug_runtime'] or package_info['editor'] or not package_info['arm64']:
        raise ValueError('Incorrect standalone package runtime/profile')
    if package_info['build_info']!=build_info:raise ValueError('Embedded source manifest differs')
    for name in package_info['resources']:
        if any(part.startswith('.env')for part in name.split('/')) or any(part in ('android','addons','docs','target','.git')for part in name.split('/')) or name.endswith(('.key','.keystore')) or 'history' in name or 'export_credentials' in name or '/.godot/editor/' in name:
            raise ValueError('Private/foreign resource in pack')
    notices=package_info['godot_license']+'\n\n'+json.dumps({'components':package_info['copyright_info'],'license_texts':package_info['license_texts']},indent=2)
    (payload/'GODOT_NOTICES.txt').write_text(notices+'\n')
    (payload/'RUST_NOTICES.txt').write_text(rust_notices(output,environment)+'\n')
    manifest={'source_commit':source,'source_dirty':dirty,'version':'0.1.0','godot':version,'template_sha256':TEMPLATE_SHA256,'derived_template_sha256':sha(derived),'target':'aarch64-apple-darwin','builder_sha256':sha(Path(__file__)),'preset_sha256':sha(ROOT/'tools/macos_export_presets.cfg'),'entry_sha256':sha(ROOT/'tools/macos_package_entry.gd'),'cargo_lock_sha256':sha(ROOT/'Cargo.lock'),'engine_profile':'debug (assertions enabled)','rust_profile':'release','staged_extension_sha256':sha(library),'built_extension_sha256':sha(built['extension']),'worker_sha256':sha(worker),'inspection':inspection,'user_profile':PROFILE,'engine_sections_sha256':hashlib.sha256(json.dumps(engine_sections,sort_keys=True).encode()).hexdigest(),'extension_sections_sha256':hashlib.sha256(json.dumps(ext_sections,sort_keys=True).encode()).hexdigest(),'resource_paths':package_info['resources'],'scope':'Local development package. No notarization, hosted inference, hardware or semantic-quality completion.'}
    (payload/'BUILD_INFO.json').write_text(json.dumps(manifest,indent=2)+'\n')
    (payload/'README.txt').write_text("""Rithmatics local demo — Apple Silicon

Open Rithmatics.app. It starts its embedded worker and model connections using your private models.json (one-time setup in MODEL_WORKER.txt). No installed Godot/Rust or worker terminal is needed. Missing configuration is shown clearly; scripted play remains available.

Start in safe green Practice. Left-click/drag a closed circle around the near cross; release to finish. Start duel resets practice chalk and begins amber preparation (default30s, adjustable). Finish a defense before zero; combat starts automatically. Red Your turn permits one successful action, then End turn/Space or Pass. Both actors' effects resolve for two seconds per action; nothing attacks while you draw/think. Sera acts once after bounded anticipation. Missing defense offers retry, not a loss. Focus loss/restart waits for Resume. Keys1–8 select tools;4/5 draw round/saw waves toward the far circle;3 repairs damaged arcs. A/H release/hold scouts. Esc cancels unfinished chalk without refund. Inspect circle arcs shows local integrity. A breach ends the duel; Study its breach to learn training bracing, then Rematch. Concede ends early without a Study reward. Scroll the sidebar for lower controls.

Ordinary turn-based save: ~/Library/Application Support/Rithmatics Local Demo/training-history-v1.json
The separate --legacy-realtime / --rival-conversation / --campaign-dialogue profiles retain demo-history-v2.json. No automatic progression migration.
Keep its .history/ directory together with the save. This profile is separate from development-project saves. Updating/moving the app does not move those saves.

For an isolated scripted demonstration, in Terminal from this folder:
./Rithmatics.app/Contents/MacOS/'Rithmatics Local Demo' --xr-mode off -- --walkthrough

Optional experimental campaign AI: close the app, then launch:
./Rithmatics.app/Contents/MacOS/'Rithmatics Local Demo' --xr-mode off -- --campaign-dialogue
The app manages the worker for this profile too. Configure private models.json as described in MODEL_WORKER.txt. Never put credentials inside the app/folder. Provider use can incur charges; semantic quality is still experimental.

This is a local ad-hoc signed development build, not notarized. It uses a debug Godot runtime (assertions enabled) with optimized Rust. Apple Silicon only; hardware/XR and live-model quality remain unverified. Build provenance: BUILD_INFO.json, also embedded in the app. Known license notices: GODOT_NOTICES.txt and RUST_NOTICES.txt. Public-release planning remains separate.
""")
    (payload/'MODEL_WORKER.txt').write_text("""The app embeds and manages its own worker. No separate terminal/server is needed for the Snap/Savant hosted profile.

One-time private settings: ~/Library/Application Support/Rithmatics Local Demo/models.json
Contents: {"SUBQ_API_KEY":"your-key"}
Set file permissions to user-only (chmod 600). Never put this file in the app or ZIP. On this development checkout, use python3 tools/configure_macos_models.py --from-env .env to copy only the existing SubQ key.

Opening the app starts the worker for the selected save, enables model tactics and accepted-history post-duel dialogue. Requests are made only for gameplay/conversation jobs, not a launch warmup. The app shows setup/failure/budget status and Reconnect AI; scripted play remains available if models are unavailable. Closing the app stops its worker. Existing limits remain 24 physical attempts per save spool, two attempts/job and one hour/session; restarting never resets spent calls. Provider usage can incur charges. No new research assessment allowance is granted.

Advanced explicit endpoint settings use the same RITHMATICS_* and TYPESAFE_* names as the README, as string-valued JSON fields; omit SUBQ_API_KEY when using other providers. Local model servers must already be running. The default hosted profile needs no local model runtime. Manual CLI worker use remains available at Rithmatics.app/Contents/Helpers/rithmatics-ai-worker.
""")
    archive=output/f'rithmatics-0.1.0-{source[:7]}-macos-arm64.zip'
    run(['/usr/bin/ditto','-c','-k','--norsrc','--noextattr','--keepParent',payload,archive],output/'zip.log',environment)
    relocated=output/'relocated';relocated.mkdir();run(['/usr/bin/ditto','-x','-k',archive,relocated],output/'extract.log',environment)
    moved_app=relocated/'Rithmatics Local Demo/Rithmatics.app';validation=output/'validation';validation.mkdir()
    moved_exe,moved_inspection=inspect_bundle(moved_app,engine_sections,ext_sections,validation,environment)
    if moved_inspection!=inspection:raise ValueError('Archive roundtrip changed app identity')
    moved_payload=relocated/PROFILE
    for path in payload.iterdir():
        if path.is_file() and sha(path)!=sha(moved_payload/path.name):raise ValueError('Archive changed standalone payload')
    run(['/usr/bin/codesign','--verify','--strict',moved_app/'Contents/Helpers/rithmatics-ai-worker'],validation/'verify-worker.log',environment)
    if sha(moved_app/'Contents/Helpers/rithmatics-ai-worker') != manifest['worker_sha256']: raise ValueError('Relocated helper differs from signed source')

    profile_saves=[Path(package_info['user_data_dir'])/name for name in ['training-history-v1.json','demo-history-v2.json']]
    before_profile=[sha(path) if path.is_file() else None for path in profile_saves]
    worker_probe_env=dict(environment,RITHMATICS_LLM_PROFILE='experimental-subq-v1',RITHMATICS_LLM_URL='http://127.0.0.1:9/chat',RITHMATICS_LLM_MODEL='subq-savant-1.4',RITHMATICS_LLM_PROVIDER_ID='mock-package',RITHMATICS_LLM_API_KEY='unused-offline',TYPESAFE_ENDPOINT='http://127.0.0.1:9/choice',TYPESAFE_MODEL='subq-snap-1.3',TYPESAFE_PROVIDER_ID='mock-package',TYPESAFE_API_KEY='unused-offline',RITHMATICS_REVIEW_PROVIDER='typesafe')
    worker_spool=validation/'empty-worker-spool'
    run([moved_app/'Contents/Helpers/rithmatics-ai-worker','--once',worker_spool],validation/'worker-startup.log',worker_probe_env,timeout=30,cwd=validation)
    if sorted(p.name for p in worker_spool.iterdir())!=['worker.lock']:raise ValueError('Empty packaged worker consumed budget or created jobs')
    snapshots=runtime_check(moved_exe,validation,environment,args.rendered_walkthrough)
    alone=validation/'app-alone';alone.mkdir()
    alone_app=alone/'Rithmatics.app';shutil.copytree(moved_app,alone_app)
    alone_exe,_=inspect_bundle(alone_app,engine_sections,ext_sections,alone,environment)
    if sha(alone_app/'Contents/Helpers/rithmatics-ai-worker') != manifest['worker_sha256']: raise ValueError('App-alone helper differs from signed source')
    import test_app_worker
    test_app_worker.exercise(alone_exe)
    snapshots['managed_models']={'app_moved_alone':True,'mock_http_calls':3,'hosted_calls':0}
    missing=validation/'missing.json'
    refused=subprocess.run([str(moved_exe),'--headless','--',f'--package-reopen={missing}'],env=environment,cwd=validation,text=True,capture_output=True,timeout=30)
    (validation/'missing-restore.log').write_text(refused.stdout+refused.stderr)
    if refused.returncode==0 or missing.exists():raise ValueError('Missing restore bootstrapped a save')
    after_profile=[sha(path) if path.is_file() else None for path in profile_saves]
    if before_profile!=after_profile:raise ValueError('Validation altered the ordinary package save')
    if subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()!=source or (not dirty and subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True).strip()):raise ValueError('Source changed during clean export')
    report={**manifest,'artifact':str(archive),'artifact_sha256':sha(archive),'artifact_bytes':archive.stat().st_size,'relocated_app':str(moved_app),'restarts':snapshots,'provider_calls':3,'hosted_provider_calls':0,'ordinary_save_unchanged':True,'packaged_worker_empty_startup':True,'missing_restore_refused':True}
    (output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print('RITHMATICS_MACOS_EXPORT_OK',archive)
if __name__=='__main__':main()
