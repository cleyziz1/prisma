//! Medidas escritas na busca: "10 km em milhas", "72 f para c", "5 gb em mb".
use crate::apps::simples;
use crate::idioma::{ingles, numero_puro, tr};

/// Cada grupo só converte dentro dele: nome mostrado, outros nomes e quanto vale na medida-base.
type Medida = (&'static str, &'static [&'static str], f64);
const GRUPOS: [&[Medida]; 7] = [
    &[("mm", &["milimetro", "milimetros"], 0.001), ("cm", &["centimetro", "centimetros"], 0.01), ("m", &["metro", "metros"], 1.0), ("km", &["quilometro", "quilometros"], 1000.0),
        ("polegadas", &["pol", "polegada", "in", "\"", "inch", "inches"], 0.0254), ("pés", &["pe", "pes", "ft", "feet"], 0.3048), ("jardas", &["jarda", "yd"], 0.9144), ("milhas", &["milha", "mi", "miles"], 1609.344)],
    &[("mg", &["miligrama", "miligramas"], 1e-6), ("g", &["grama", "gramas"], 0.001), ("kg", &["quilo", "quilos", "kilo", "kilos", "quilograma"], 1.0), ("t", &["tonelada", "toneladas"], 1000.0),
        ("libras", &["libra", "lb", "lbs"], 0.45359237), ("onças", &["onca", "oncas", "oz"], 0.028349523125), ("arrobas", &["arroba"], 15.0)],
    &[("ml", &["mililitro", "mililitros"], 0.001), ("l", &["litro", "litros"], 1.0), ("m³", &["m3"], 1000.0), ("galões", &["galao", "galoes", "gal"], 3.785411784), ("xícaras", &["xicara", "xicaras"], 0.24), ("colheres de sopa", &["colher", "colheres"], 0.015)],
    &[("bytes", &["b", "byte"], 1.0), ("KB", &["kb"], 1024.0), ("MB", &["mb", "mega", "megas"], 1048576.0), ("GB", &["gb", "giga", "gigas"], 1073741824.0), ("TB", &["tb", "tera", "teras"], 1099511627776.0)],
    &[("segundos", &["s", "seg", "segundo"], 1.0), ("minutos", &["min", "minuto"], 60.0), ("horas", &["h", "hora"], 3600.0), ("dias", &["dia"], 86400.0), ("semanas", &["semana"], 604800.0), ("anos", &["ano"], 31557600.0)],
    &[("km/h", &["kmh", "kph"], 1.0), ("m/s", &["ms"], 3.6), ("mph", &["mi/h"], 1.609344), ("nós", &["nos", "no", "knots"], 1.852)],
    &[("m²", &["m2"], 1.0), ("km²", &["km2"], 1e6), ("hectares", &["hectare", "ha"], 1e4), ("alqueires paulistas", &["alqueire", "alqueires"], 24200.0), ("acres", &["acre"], 4046.8564224), ("pés²", &["ft2", "pes2"], 0.09290304)],
];

/// Nomes em inglês que não são iguais aos daqui.
const INGLES: [(&str, &str); 31] = [("yards", "jarda"), ("yard", "jarda"), ("mile", "milha"), ("foot", "pe"), ("meter", "metro"), ("meters", "metro"), ("kilometer", "km"), ("kilometers", "km"), ("centimeter", "cm"), ("centimeters", "cm"), ("millimeters", "mm"),
    ("gram", "grama"), ("grams", "grama"), ("kilogram", "kg"), ("kilograms", "kg"), ("ton", "t"), ("tons", "t"), ("pound", "libra"), ("pounds", "libra"), ("ounce", "oz"), ("ounces", "oz"), ("liter", "litro"), ("liters", "litro"), ("gallon", "gal"), ("gallons", "gal"),
    ("cup", "xicara"), ("cups", "xicara"), ("tbsp", "colher"), ("tablespoon", "colher"), ("tablespoons", "colher"), ("knot", "nos")];
const TEMPO: [(&str, &str); 14] = [("second", "s"), ("seconds", "s"), ("sec", "s"), ("minute", "min"), ("minutes", "min"), ("hour", "h"), ("hours", "h"), ("hr", "h"), ("day", "dia"), ("days", "dia"), ("week", "semana"), ("weeks", "semana"), ("year", "ano"), ("years", "ano")];
fn e(m: &Medida, s: &str) -> bool {
    let s = if ingles() { INGLES.iter().chain(&TEMPO).find(|x| x.0 == s).map_or(s, |x| x.1) } else { s };
    simples(m.0) == s || m.1.contains(&s)
}
fn grau(s: &str) -> Option<(&'static str, f64, f64)> {
    match s.trim_start_matches('°').trim_start_matches("graus").trim() { "c" | "celsius" => Some(("°C", 1.0, 0.0)), "f" | "fahrenheit" => Some(("°F", 5.0 / 9.0, 32.0)), "k" | "kelvin" => Some(("K", 1.0, 273.15)), _ => None }
}

/// O número pronto para copiar e o nome da medida.
pub fn converter(texto: &str) -> Option<(String, &'static str)> {
    let s = simples(texto.trim());
    let (de, para) = [" em ", " para ", " to ", " in ", "->", "="].iter().find_map(|k| s.split_once(k))?;
    let (de, para) = (de.trim(), para.trim());
    let n = de.char_indices().find(|(i, c)| !(c.is_ascii_digit() || ",.".contains(*c) || (*i == 0 && *c == '-'))).map_or(de.len(), |x| x.0);
    let (num, unidade) = (de[..n].trim(), de[n..].trim());
    let v: f64 = numero_puro(num).parse().ok()?;
    let (r, nome) = if let (Some(a), Some(b)) = (grau(unidade), grau(para)) { ((v - a.2) * a.1 / b.1 + b.2, b.0) } else {
        GRUPOS.iter().find_map(|g| Some((g.iter().find(|m| e(m, unidade))?, g.iter().find(|m| e(m, para))?))).map(|(a, b)| (v * a.2 / b.2, b.0))?
    };
    if !r.is_finite() { return None; }
    // Quatro casas bastam para ler; números pequenos guardam os algarismos que importam.
    let casas = if r.abs() >= 1.0 || r == 0.0 { 4 } else { (4 - r.abs().log10().floor() as i32).clamp(4, 8) };
    let p = 10f64.powi(casas);
    Some((crate::calc::escrever((r * p).round() / p), tr(nome)))
}

#[cfg(test)]
mod testes {
    use super::converter;
    #[test]
    fn medidas() {
        for (s, r) in [("10 km em milhas", "6,2137 milhas"), ("72 F para C", "22,2222 °C"), ("-40 c em f", "-40 °F"), ("5gb em mb", "5120 MB"), ("1,5 h em minutos", "90 minutos"), ("1 pé em cm", "30,48 cm"), ("100 km/h em m/s", "27,7778 m/s"), ("2 xícaras em ml", "480 ml"), ("1 mm em km", "0,000001 km"), ("0 c em k", "273,15 K"), ("1.500,5 g em kg", "1,5005 kg")] {
            assert_eq!(converter(s).map(|(v, n)| format!("{v} {n}")).as_deref(), Some(r), "{s}");
        }
        for s in ["", "10 km", "10 km em kg", "foto em png", "km em m", "aula em casa", "2+2=4"] { assert_eq!(converter(s), None, "{s}"); }
        let _en = crate::idioma::EmIngles::novo();
        for (s, r) in [("10 km in miles", "6.2137 miles"), ("1,500.5 grams to kg", "1.5005 kg"), ("2 cups to ml", "480 ml"), ("90 minutes to hours", "1.5 hours"), ("6 foot to cm", "182.88 cm")] {
            assert_eq!(converter(s).map(|(v, n)| format!("{v} {n}")).as_deref(), Some(r), "{s}");
        }
    }
}
