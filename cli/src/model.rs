use wincode::{SchemaRead, SchemaWrite};

#[derive(Debug, SchemaRead, SchemaWrite)]
pub enum MessageType {
    Create,
    Join,
    Broadcast,
}

#[derive(Debug, SchemaRead, SchemaWrite)]
pub enum KeyType {
    RequestKey,
}

#[derive(Debug, SchemaRead, SchemaWrite)]
pub struct Message {
    pub name: String,
    pub roomname: String,
    pub userid: String,
    pub message_type: MessageType,
    pub key_type: KeyType,
}
