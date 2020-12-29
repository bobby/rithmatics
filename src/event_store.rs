use std::sync::Arc;
use std::convert::TryInto;
use cloudevents::{AttributesReader, AttributesWriter};
use sled::{transaction::TransactionResult, Db, IVec, Transactional, Tree};

const LOG_TREE:     &'static str = "log";
const EVENTS_TREE:  &'static str = "events";
const STREAMS_TREE: &'static str = "streams";

#[derive(Debug)]
pub struct EventStore {
    db: Arc<Db>,
    log: Tree,
    events: Tree,
    streams: Tree,
}

#[derive(Debug)]
pub struct EventAppendError;

fn u64_to_ivec(number: u64) -> IVec {
    IVec::from(number.to_be_bytes().to_vec())
}

fn ivec_to_u64(bytes: IVec) -> Option<u64> {
    match bytes.as_ref().try_into() {
        Ok(byte_array) => Some(u64::from_be_bytes(byte_array)),
        Err(_) => None,
    }
}

impl EventStore {
    pub fn new(db: Arc<Db>) -> sled::Result<EventStore> {
        let log = db.open_tree(String::from(LOG_TREE))?;
        let events = db.open_tree(String::from(EVENTS_TREE))?;
        let streams = db.open_tree(String::from(STREAMS_TREE))?;
        Ok(EventStore {
            db,
            log,
            events,
            streams,
        })
    }

    pub fn append(&self, event: &cloudevents::Event) -> TransactionResult<u64, EventAppendError> {
        (&self.log, &self.events, &self.streams).transaction(|(tx_log, tx_events, tx_streams)| {
            // Generate log id for this event and insert event into log
            let id = tx_log.generate_id()?;
            let id_vec = u64_to_ivec(id);
            tx_log.insert(
                &id_vec,
                serde_json::to_vec(event).unwrap(), // TODO: properly handle error instead of unwrap()
            )?;

            // Insert Event ID lookup index
            tx_events.insert(event.id(), &id_vec)?;

            // If subject is present, increment subject offset and append onto subject index
            if let Some(subject) = event.subject() {
                let mut stream = tx_streams
                    .get(subject)?
                    .map(|ov| ov.to_vec())
                    .unwrap_or_else(|| vec![]);
                stream.extend_from_slice(id_vec.as_ref());
                tx_streams.insert(subject, stream)?;
            }

            tx_log.flush();
            tx_events.flush();
            tx_streams.flush();

            Ok(id)
        })
    }

    // Changes the given event's subject to the given subject
    pub fn publish(
        &self,
        subject: impl Into<String>,
        event: &mut cloudevents::Event,
    ) -> TransactionResult<u64, EventAppendError> {
        event.set_subject(Some(subject));
        self.append(event)
    }

    pub fn get(&self, offset: u64) -> sled::Result<Option<cloudevents::Event>> {
        match self.log.get(u64_to_ivec(offset))? {
            None => Ok(None),
            Some(value_bytes) => Ok(serde_json::from_slice(&value_bytes).unwrap()), // TODO: handle error here
        }
    }

    pub fn lookup(&self, id: impl Into<String>) -> sled::Result<Option<cloudevents::Event>> {
        match self.events.get(&id.into())? {
            None => Ok(None),
            Some(offset_bytes) => match ivec_to_u64(offset_bytes) {
                None => Ok(None),
                Some(offset) => self.get(offset),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use cloudevents::{EventBuilder, EventBuilderV10};

    #[test]
    fn append_get_lookup() -> sled::Result<()> {
        let db = sled::Config::new().temporary(true).open()?;

        let event_store = EventStore::new(db)?;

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
            let event_get = event_store
                .get(append_result)
                .expect(&*format!("Can't get event with id {}", append_result));
            println!("event_store.get({}) => {:?}", append_result, event_get);
            assert!(event_get.is_some());

            let event_lookup = event_store.lookup("foo").expect("Can't lookup key \"foo\"");
            println!("event_store.lookup(\"foo\") => {:?}", event_lookup);
            assert!(event_lookup.is_some());

            assert_eq!(event_get, event_lookup);
        } else {
            return Err(sled::Error::Unsupported("Append failed".to_string()));
        }

        Ok(())
    }

    #[test]
    fn publish_get_lookup() -> sled::Result<()> {
        let db = sled::Config::new().temporary(true).open()?;

        let event_store = EventStore::new(db)?;

        let mut event = EventBuilderV10::new()
            .id("foo")
            .source("http://localhost:8080")
            .ty("barred")
            .time(Utc::now())
            .build()
            .unwrap();

        println!("Created event {:?}", event);

        if let Ok(publish_result) = event_store.publish("my-stream", &mut event) {
            println!("Publish result {}", publish_result);
            let event_get = event_store
                .get(publish_result)
                .expect(&*format!("Can't get event with id {}", publish_result));
            println!("event_store.get({}) => {:?}", publish_result, event_get);
            assert!(event_get.is_some());

            let event_lookup = event_store.lookup("foo").expect("Can't lookup key \"foo\"");
            println!("event_store.lookup(\"foo\") => {:?}", event_lookup);
            assert!(event_lookup.is_some());

            assert_eq!(event_get, event_lookup);

            let stream_lookup = event_store.streams.get("my-stream")?.unwrap();
            assert_eq!(stream_lookup, u64_to_ivec(publish_result));
        } else {
            return Err(sled::Error::Unsupported("Publish failed".to_string()));
        }

        Ok(())
    }
}
