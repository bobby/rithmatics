use std::convert::TryInto;
use cloudevents::{AttributesReader};
use sled::{transaction::TransactionResult, Config, Db, Transactional, Tree, IVec};

const EVENTS_TREE: &'static str = "events";
const LOG_TREE: &'static str = "log";

#[derive(Debug)]
pub struct SledEventStore {
    path: String,
    temporary: bool,
    db: Option<Db>,
    events: Option<Tree>,
    log: Option<Tree>,
}

struct EventAppendError;

fn u64_to_ivec(number: u64) -> IVec {
    IVec::from(number.to_be_bytes().to_vec())
}

fn ivec_to_u64(bytes: IVec) -> u64 {
    u64::from_be_bytes(bytes.as_ref().try_into().unwrap())
}

impl SledEventStore {
    fn temporary(path: String) -> SledEventStore {
        SledEventStore {
            path,
            temporary: true,
            db: None,
            events: None,
            log: None,
        }
    }

    fn new(path: String) -> SledEventStore {
        SledEventStore {
            path,
            temporary: false,
            db: None,
            events: None,
            log: None,
        }
    }

    fn open(&mut self) -> sled::Result<()> {
        let db = Config::default()
            .path(&self.path.to_owned())
            .temporary(self.temporary)
            .open()?;
        self.events = Some(db.open_tree(String::from(EVENTS_TREE))?);
        self.log = Some(db.open_tree(String::from(LOG_TREE))?);
        self.db = Some(db);
        Ok(())
    }

    fn close(&mut self) -> sled::Result<()> {
        self.db = None;
        self.events = None;
        self.log = None;
        Ok(())
    }

    fn append(&self, event: &cloudevents::Event) -> TransactionResult<u64, EventAppendError> {
        // TODO: don't use unwrap(), but rather properly handle errors here
        (self.events.as_ref().unwrap(), self.log.as_ref().unwrap()).transaction(
            |(tx_events, tx_log)| {
                // Generate log id and insert event in log
                let id = tx_events.generate_id()?;
                let id_vec = u64_to_ivec(id);
                tx_log.insert(
                    &id_vec,
                    serde_json::to_vec(event).unwrap(), // TODO: properly handle error instead of unwrap()
                )?;

                // Insert Event ID lookup index
                tx_events.insert(
                    event.id(),
                    &id_vec,
                )?;

                tx_events.flush();
                tx_log.flush();

                Ok(id)
            },
        )
    }

    fn get(&self, offset: u64) -> sled::Result<Option<cloudevents::Event>> {
        match self
            .log
            .as_ref()
            .unwrap() // TODO: handle error here
            .get(u64_to_ivec(offset))?
        {
            None => Ok(None),
            Some(value_bytes) => Ok(serde_json::from_slice(&value_bytes).unwrap()), // TODO: handle error here
        }
    }

    fn lookup(&self, id: impl Into<String>) -> sled::Result<Option<cloudevents::Event>> {
        match self
            .events
            .as_ref()
            .unwrap() // TODO: handle error here
            .get(&id.into())?
        {
            None => Ok(None),
            Some(offset) => self.get(ivec_to_u64(offset)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use cloudevents::{EventBuilder, EventBuilderV10};

    #[test]
    fn construction_initiation_close() {
        let path = "construction_initiation_close".to_string();
        let p = path.clone();

        let mut event_store = SledEventStore::temporary(path);
        assert_eq!(event_store.path, p);
        assert!(event_store.db.is_none());
        assert!(event_store.events.is_none());
        assert!(event_store.log.is_none());

        let open_result = event_store.open();
        assert!(open_result.is_ok());
        assert_eq!(event_store.path, p);
        assert!(event_store.db.is_some());
        assert!(event_store.events.is_some());
        assert!(event_store.log.is_some());

        let close_result = event_store.close();
        assert!(close_result.is_ok());
        assert_eq!(event_store.path, p);
        assert!(event_store.db.is_none());
        assert!(event_store.events.is_none());
        assert!(event_store.log.is_none());
    }

    #[test]
    fn append_get_lookup() -> Result<(), String> {
        let path = "append_get_lookup".to_string();
        let mut event_store = SledEventStore::temporary(path);
        let open_result = event_store.open();

        assert!(open_result.is_ok());

        let event = EventBuilderV10::new()
            .id("foo")
            .source("http://localhost:8080")
            .ty("barred")
            .time(Utc::now())
            .build()
            .unwrap();

        println!("Created event {:?}", event);

        if let Ok(append_result) = event_store.append(&event) {
            println!("Append result {}", append_result);
            let event_get = event_store.get(append_result).expect(
                &*format!("Can't get event with id {}", append_result)
            );
            println!("event_store.get({}) => {:?}", append_result, event_get);
            assert!(event_get.is_some());

            let event_lookup  = event_store.lookup("foo").expect(
                "Can't lookup key \"foo\""
            );
            println!("event_store.lookup(\"foo\") => {:?}", event_lookup);
            assert!(event_lookup.is_some());

            assert_eq!(event_get, event_lookup);
        } else {
            return Err("Append failed".to_string())
        }

        let close_result = event_store.close();
        assert!(close_result.is_ok());

        Ok(())
    }
}
