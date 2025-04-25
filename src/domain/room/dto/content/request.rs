use serde::{Deserialize, Serialize};

use crate::domain::room::entity::RoomContent;

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct NewRoomContent {
    content_id: i32,
}

impl NewRoomContent {
    pub fn get_content_id(&self) -> i32 {
        self.content_id
    }

    pub fn to_entity(&self, room_id: i32) -> RoomContent {
        RoomContent::new(room_id, self.content_id)
    }
}
