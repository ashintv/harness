pub enum Role {
    System,
    User,
    Assistant,
}

pub struct Message{
   pub role: Role,
   pub content: String
}

