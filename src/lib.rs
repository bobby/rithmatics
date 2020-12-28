mod event_store;

use std::sync::Arc;
use sled::Db;
use event_store::EventStore;
use gdnative::prelude::*;
use rust_fsm::*;

state_machine! {
    derive(Debug)
    Line(NotDrawing)

    NotDrawing(StartWarding)        => Warding,
    Warding(StartDrawing)           => DrawingWarding,
    DrawingWarding(StopDrawing)     => NotDrawing [WardingLine],
    Warding(StartForbiddance)       => Forbiddance,
    Warding(StartVigor)             => Vigor,
    Warding(StartMaking)            => Making,

    NotDrawing(StartForbiddance)    => Forbiddance,
    Forbiddance(StartDrawing)       => DrawingForbiddance,
    DrawingForbiddance(StopDrawing) => NotDrawing [ForbiddanceLine],
    Forbiddance(StartWarding)       => Warding,
    Forbiddance(StartVigor)         => Vigor,
    Forbiddance(StartMaking)        => Making,

    NotDrawing(StartVigor)          => Vigor,
    Vigor(StartDrawing)             => DrawingVigor,
    DrawingVigor(StopDrawing)       => NotDrawing [VigorLine],
    Vigor(StartWarding)             => Warding,
    Vigor(StartForbiddance)         => Forbiddance,
    Vigor(StartMaking)              => Making,

    NotDrawing(StartMaking)         => Making,
    Making(StartDrawing)            => DrawingMaking,
    DrawingMaking(StopDrawing)      => Making,
    Making(ExitDrawing)             => NotDrawing [MakingLine],
    Making(StartWarding)            => Warding,
    Making(StartForbiddance)        => Forbiddance,
    Making(StartVigor)              => Vigor,
}

pub struct InputEventTranslator {
    event_store:   Arc<EventStore>,
    state_machine: StateMachine<Line>,
}

impl InputEventTranslator {
    pub fn new(event_store: Arc<EventStore>) -> Self {
        InputEventTranslator {
            event_store,
            state_machine: StateMachine::new(),
        }
    }

    pub fn translate(&mut self, input_event: Ref<InputEvent, Shared>) {
        let machine = &mut self.state_machine;
        godot_print!("old state {:?}", machine.state());

        let event = unsafe {
            input_event.assume_safe()
        };

        let signal =
            if event.is_action_released("warding") {
                Some(LineInput::StartWarding)
            } else if event.is_action_released("forbiddance") {
                Some(LineInput::StartForbiddance)
            } else if event.is_action_released("vigor") {
                Some(LineInput::StartVigor)
            } else if event.is_action_released("making") {
                Some(LineInput::StartMaking)
            } else if event.is_action_pressed("drawing", false) {
                Some(LineInput::StartDrawing)
            } else if event.is_action_released("drawing") {
                Some(LineInput::StopDrawing)
            } else if event.is_action_released("exit_drawing") {
                Some(LineInput::ExitDrawing)
            } else {
                None
            };

        if let Some(signal) = signal {
            let output = machine.consume(&signal);

            // TODO: temporary!
            godot_print!("new state {:?}", machine.state());
            godot_print!("output {:?}", output);
            godot_print!("input event: {:?}", event.as_text().to_string());
        }
    }
}

#[derive(NativeClass)]
#[inherit(Node)]
pub struct Rithmatics {
    db: Option<Arc<Db>>,
    event_store: Option<Arc<EventStore>>,
    input_translator: Option<InputEventTranslator>,
}

const EVENTS_PATH: &str = "data/events/";

impl Rithmatics {
    fn new(_owner: &Node) -> Self {
        Rithmatics {
            db: None,
            event_store: None,
            input_translator: None,
        }
    }

    fn open(&mut self, db_path: &str) -> Result<(), GodotError> {
        let directory = gdnative::api::Directory::new();
        directory.open("user://")?;
        if !directory.dir_exists(db_path) {
            godot_print!("Sled DB path doesn't exist yet, creating: {}", db_path);
            directory.make_dir_recursive(db_path)?;
        }
        let full_path = format!(
            "{}/{}",
            gdnative::api::os::OS::godot_singleton().get_user_data_dir(),
            db_path
        );
        godot_print!("Sled DB path for EventStore, full_path: {}", full_path);
        match sled::open(full_path) {
            Ok(db) => {
                let db_arc = Arc::new(db);
                self.db = Some(db_arc.clone());
                match EventStore::new(db_arc.clone()) {
                    Ok(event_store) => {
                        let event_store_arc = Arc::new(event_store);
                        self.event_store = Some(event_store_arc.clone());
                        self.input_translator = Some(InputEventTranslator::new(event_store_arc.clone()));
                        Ok(())
                    },
                    Err(e) => {
                        godot_print!("Failed to create EventStore: {}", e);
                        Err(GodotError::Failed)
                    }
                }
            },
            Err(e) => {
                godot_print!("Failed to open sled DB: {}", e);
                Err(GodotError::Failed)
            }
        }
    }
}

#[methods]
impl Rithmatics {
    // To make a method known to Godot, use the #[export] attribute.
    // In Godot, script "classes" do not actually inherit the parent class.
    // Instead, they are "attached" to the parent object, called the "owner".
    //
    // In order to enable access to the owner, it is passed as the second
    // argument to every single exposed method. As a result, all exposed
    // methods MUST have `owner: &BaseClass` as their second arguments,
    // before all other arguments in the signature.
    #[export]
    fn _ready(&mut self, owner: &Node) {
        // The `godot_print!` macro works like `println!` but prints to the Godot-editor
        // output tab as well.
        match self.open(EVENTS_PATH) {
            Ok(()) => godot_print!("Game event engine ready!"),
            Err(e) => {
                godot_print!("Exiting due to Error! {}", e);
                match owner.get_tree() {
                    Some(tree) => {
                        godot_print!("Quitting Godot");
                        unsafe { tree.assume_safe().quit(1) }
                    },
                    None => {
                        godot_print!("Quitting Rust");
                        std::process::exit(1)
                    }
                };
            }
        };
    }

    #[export]
    fn _unhandled_input(&mut self, _owner: &Node, local_event: Ref<InputEvent, Shared>) {
        if let Some(translator) = &mut self.input_translator {
            translator.translate(local_event);
        }
    }
}

// Function that registers all exposed classes to Godot
fn init(handle: InitHandle) {
    // Register the new `Rithmatics` type we just declared.
    handle.add_class::<Rithmatics>();
}

// Macro that creates the entry-points of the dynamic library.
godot_init!(init);
