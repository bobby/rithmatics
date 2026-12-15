#!/usr/bin/env python3
"""Configure this user's Mac app. Copy only SUBQ_API_KEY; never execute an env file."""
import argparse
import json
import os
from pathlib import Path
import tempfile

DEFAULT = Path.home() / 'Library/Application Support/Rithmatics Local Demo/models.json'

def configure(source, destination=DEFAULT):
    destination=Path(destination)
    if destination.exists():
        raise ValueError('AI configuration already exists; edit it directly to preserve your settings.')
    # Values stay literal: no shell expansion, command substitution, or unrelated secrets.
    key=None
    for line in Path(source).read_text().splitlines():
        name,sep,value=line.strip().removeprefix('export ').partition('=')
        if sep and name.strip()=='SUBQ_API_KEY':
            value=value.strip()
            if len(value)>=2 and value[0]==value[-1] and value[0] in "\"'": value=value[1:-1]
            if key is not None: raise ValueError('Duplicate SUBQ_API_KEY.')
            key=value
    if not key: raise ValueError('No SUBQ_API_KEY found. Add one to the private env file first.')
    destination.parent.mkdir(parents=True,exist_ok=True)
    fd,temporary=tempfile.mkstemp(prefix='.models-',dir=destination.parent)
    try:
        os.fchmod(fd,0o600)
        with os.fdopen(fd,'w') as output:
            json.dump({'SUBQ_API_KEY':key},output);output.write('\n');output.flush();os.fsync(output.fileno())
        # Exclusive publication also refuses a configuration created concurrently.
        os.link(temporary,destination)
    finally: os.unlink(temporary)
    return destination

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--from-env',type=Path,required=True)
    args=parser.parse_args()
    try: print('Configured private app AI settings:',configure(args.from_env))
    except (OSError,ValueError): parser.exit(1,'Could not configure AI. Ensure a single nonempty SUBQ_API_KEY and no existing models.json. No credentials were printed.\n')
