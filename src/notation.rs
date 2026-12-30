//! Structural speech projection of the core's published MathML.
use anyhow::{Context, Result, bail, ensure};
use mathscribe::PublishedMath;
use roxmltree::{Document, Node};

pub(crate) fn reading(math: &PublishedMath) -> Result<String> {
    let doc = Document::parse(math.mathml()).context("invalid published MathML")?;
    let root = doc.root_element();
    ensure!(root.tag_name().name() == "math", "expected MathML root");
    let notation = speak(root)?;
    let mut ranges = Vec::new();
    let mut values = math.domain().iter().copied().peekable();
    while let Some(start) = values.next() {
        let mut end = start;
        while values
            .peek()
            .is_some_and(|next| end.checked_add(1) == Some(*next))
        {
            end = values.next().context("missing coordinate")?;
        }
        ranges.push(if start == end {
            start.to_string()
        } else {
            format!("{start} through {end} inclusive")
        });
    }
    let domain = if ranges.is_empty() {
        "empty".into()
    } else {
        ranges.join(", ")
    };
    Ok(format!("{notation}. Valid coordinates: [{}].", domain))
}

fn speak(node: Node<'_, '_>) -> Result<String> {
    ensure!(
        node.tag_name().namespace() == Some("http://www.w3.org/1998/Math/MathML"),
        "unexpected MathML namespace"
    );
    let children: Vec<_> = node.children().filter(Node::is_element).collect();
    let name = node.tag_name().name();
    let token = || -> Result<&str> {
        ensure!(children.is_empty(), "nested MathML token");
        node.text().context("empty MathML token")
    };
    match name {
        "mi" | "mn" | "mtext" => Ok(token()?.to_owned()),
        "mo" => Ok(match token()? {
            "+" => "plus",
            "−" | "-" => "minus",
            "=" => "equals",
            "≈" => "approximately equals",
            "<" => "less than",
            ">" => "greater than",
            "≤" => "less than or equal to",
            "≥" => "greater than or equal to",
            "≠" => "not equal to",
            "×" | "·" => "times",
            "∈" => "in",
            "|" => "such that",
            "⁡" => "of",
            "," => "comma",
            "(" => "open parenthesis",
            ")" => "close parenthesis",
            "{" => "open brace",
            "}" => "close brace",
            "/" => "divided by",
            other => other,
        }
        .to_owned()),
        "mspace" => {
            ensure!(children.is_empty(), "invalid mspace");
            Ok(String::new())
        }
        "math" | "mrow" => {
            let parts = children
                .into_iter()
                .map(speak)
                .collect::<Result<Vec<_>>>()?;
            let joined = parts
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            Ok(joined)
        }
        "mfrac" | "msub" | "msup" => {
            ensure!(children.len() == 2, "invalid {name} arity");
            let a = speak(children[0])?;
            let b = speak(children[1])?;
            Ok(match name {
                "mfrac" => format!("({a}) divided by ({b})"),
                "msub" if a == "log" => format!("logarithm base {b}"),
                "msub" => format!("({a}) subscript ({b})"),
                _ => format!("({a}) to the power ({b})"),
            })
        }
        _ => bail!("unsupported published MathML element {name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structural_speech_preserves_nested_operands() -> Result<()> {
        let xml = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><msub><mi>log</mi><mn>2</mn></msub><mo>⁡</mo><mfrac><msup><mi>x</mi><mn>3</mn></msup><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></mfrac><mo>≈</mo><mn>3</mn><mtext>cents</mtext></mrow></math>"#;
        let doc = Document::parse(xml)?;
        assert_eq!(
            speak(doc.root_element())?,
            "logarithm base 2 of ((x) to the power (3)) divided by (n plus 1) approximately equals 3 cents"
        );
        let unknown = Document::parse(
            r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mtable/></math>"#,
        )?;
        assert!(speak(unknown.root_element()).is_err());
        let malformed = Document::parse(
            r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>1</mn></mfrac></math>"#,
        )?;
        assert!(speak(malformed.root_element()).is_err());
        Ok(())
    }
}
