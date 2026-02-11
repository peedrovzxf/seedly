pub struct ANSI;

impl ANSI {
    pub fn rgb(text: &str, r: u8, g: u8, b: u8) -> String {
        format!("\x1b[38;2;{};{};{}m{}\x1b[0m", r, g, b, text)
    }

    pub fn gradient(text: &str, start: (u8, u8, u8), end: (u8, u8, u8)) -> String {
        let chars: Vec<char> = text.chars().collect();
        let len: usize = chars.len();
        if len == 0 {
            return String::new();
        }

        let mut result: String = String::new();

        for (i, c) in chars.iter().enumerate() {
            let t: f32 = i as f32 / (len - 1).max(1) as f32;

            let r: f32 = start.0 as f32 + (end.0 as f32 - start.0 as f32) * t;
            let g: f32 = start.1 as f32 + (end.1 as f32 - start.1 as f32) * t;
            let b: f32 = start.2 as f32 + (end.2 as f32 - start.2 as f32) * t;

            result.push_str(&Self::rgb(&c.to_string(), r as u8, g as u8, b as u8));
        }

        result
    }

    pub fn reset() -> &'static str {
        "\x1b[0m"
    }
}
