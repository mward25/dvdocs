
#[derive(Serialize, Deserialize)]
pub struct Source {
    name: String,
    /// Location
    url: Url
}

#[derive(Serialize, Deserialize)]
pub struct Sources {
    // Vector<Source>
    sources: HashMap<String, Source>
}
