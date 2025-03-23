use regex::Regex;

pub fn is_valid(file_name: &str) -> bool {
    let image_regex = Regex::new(r#"^.*\.(jpg|jpeg|png|webp|avif|svg)$"#).unwrap();
    image_regex.is_match(file_name)
}
