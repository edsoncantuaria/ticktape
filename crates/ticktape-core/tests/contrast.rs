fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap() as f64 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap() as f64 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap() as f64 / 255.0;
    0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b)
}

fn contrast_ratio(a: &str, b: &str) -> f64 {
    let la = luminance(a);
    let lb = luminance(b);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn assert_aa(name: &str, fg: &str, bg: &str, min: f64) {
    let ratio = contrast_ratio(fg, bg);
    assert!(
        ratio >= min,
        "{name} contrast {ratio:.2} < {min} (fg={fg} bg={bg})"
    );
}

#[test]
fn dark_theme_contrast_aa() {
    let charcoal = "#111110";
    let panel = "#1A1A18";
    let white = "#F2EEE4";
    let secondary = "#9A968B";
    let vermilion = "#E8452A";
    let amber = "#E0961F";
    let green = "#4FB383";

    assert_aa("dark: white on charcoal", white, charcoal, 4.5);
    assert_aa("dark: white on panel", white, panel, 4.5);
    assert_aa("dark: secondary on charcoal", secondary, charcoal, 4.5);
    assert_aa("dark: secondary on panel", secondary, panel, 4.5);
    assert_aa("dark: vermilion on charcoal", vermilion, charcoal, 3.0); // large UI signal
    assert_aa("dark: amber on charcoal", amber, charcoal, 3.0);
    assert_aa("dark: green on charcoal", green, charcoal, 3.0);
}

#[test]
fn light_theme_contrast_aa() {
    let paper = "#F1EDE3";
    let ink = "#181816";
    let vermilion = "#C42E15";
    assert_aa("light: ink on paper", ink, paper, 4.5);
    assert_aa("light: vermilion on paper", vermilion, paper, 3.0);
}
