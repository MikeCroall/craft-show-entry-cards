use typst_bake::{IntoDict, IntoValue, Result, document};

#[derive(Debug, Default, Clone, PartialEq, Eq, IntoValue, IntoDict)]
pub struct TypstInputs {
    pub title: String,
    pub contact_details: Option<String>,
    pub entrants_name: Option<String>,
    pub entrants_age: Option<String>,
    pub section: Option<String>,
}

pub fn render_to_bytes(inputs: TypstInputs) -> Result<Vec<u8>> {
    document!("entry-card.typ").with_inputs(inputs).to_pdf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typst_compiles() {
        render_to_bytes(Default::default()).expect("typst compile error");
    }

    #[test]
    fn typst_compiles_with_inputs() {
        render_to_bytes(TypstInputs {
            title: "test-file.pdf".to_string(),
            contact_details: Some("Example Contact Details".to_string()),
            entrants_name: None,
            section: Some("Sketch/Drawing".to_string()),
            entrants_age: Some("12".to_string()),
        })
        .expect("typst compile error");
    }
}
