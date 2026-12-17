
use crate::nucleo::demo_entries;
pub fn grafico() -> String {
    let mut bars = String::new();
    for (i, e) in demo_entries().iter().enumerate() {
        let h = e.ease * 21.0;
        bars.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"70\" height=\"{}\" rx=\"9\" fill=\"#34d399\"/><text x=\"{}\" y=\"330\" text-anchor=\"middle\" fill=\"#e2e8f0\" font-family=\"sans-serif\" font-size=\"15\">{}</text>",
            70 + i * 112, 300.0 - h, h, 105 + i * 112, &e.date[5..]));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"370\" viewBox=\"0 0 640 370\"><rect width=\"640\" height=\"370\" rx=\"20\" fill=\"#04150f\"/><text x=\"36\" y=\"48\" fill=\"#f1f5f9\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\">ARA 1127 · ease by session</text>{}</svg>\n", bars)
}
