use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct UpdateRoomRequest {
    content_type: String,
    contents: Vec<Content>,
}

impl UpdateRoomRequest {
    pub fn get_content_type(&self) -> &str {
        &self.content_type
    }

    pub fn get_contents(&self) -> &Vec<Content> {
        &self.contents
    }

    pub fn get_content_ids(&self) -> Vec<i32> {
        self.contents.iter().map(|c| c.get_id()).collect()
    }
}

#[derive(Debug, Deserialize)]
pub struct Content {
    id: i32,
}

impl Content {
    pub fn get_id(&self) -> i32 {
        self.id
    }
}
