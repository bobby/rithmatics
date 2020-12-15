pub mod event_store;

use event_store::EventStore;
use gdnative::prelude::*;

#[derive(NativeClass)]
#[inherit(Node)]
pub struct Rithmatics {
    event_store: Option<EventStore>,
}

const EVENTS_PATH: &str = "data/events/";

impl Rithmatics {
    fn new(_owner: &Node) -> Self {
        Rithmatics { event_store: None }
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
                match EventStore::new(db) {
                    Ok(event_store) => {
                        self.event_store = Some(event_store);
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
            Ok(()) => godot_print!("Hello, world!"),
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
}

// Function that registers all exposed classes to Godot
fn init(handle: InitHandle) {
    // Register the new `Rithmatics` type we just declared.
    handle.add_class::<Rithmatics>();
}

// Macro that creates the entry-points of the dynamic library.
godot_init!(init);
