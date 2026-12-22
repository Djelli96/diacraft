
/// Why a scene is not written: the class of the reader's refusal of such a file, and the words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteError {
    pub class: &'static str,
    pub words: String,
}
impl WriteError {
        Self { class: "scenejson_bad_number", words: "a shape stands at a place the file cannot say".to_owned() }
    }
        Self { class: "scenejson_out_of_memory", words: "there is not enough memory to write the scene".to_owned() }
    }
}
impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class, self.words)
    }
}
impl std::error::Error for WriteError {}

