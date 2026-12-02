use crate::models::SyllableDictionary;

static CMUDICT: SyllableDictionary = include!(concat!(env!("OUT_DIR"), "/cmudict.rs"));

#[derive(Debug)]
pub struct SyllableRepo;

impl SyllableRepo {
    pub fn dictionary() -> &'static SyllableDictionary {
        &CMUDICT
    }
}
