#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubApiResponse { pub status: u16, pub location: Option<String>, pub body: Vec<u8> }
