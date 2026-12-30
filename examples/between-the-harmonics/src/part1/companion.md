# Rust companion

Copy this source to `src/companion.rs` in the example book, or use the repository’s shipped source. Run the commands in [Reading the evidence](evidence.html).

````rust
//! Separate Rust exercises using the public Mathscribe API.
use mathscribe::{
    Comparison, Document, Expression, FieldBinding, InputSource, OrderedData, Predicate,
    PredicateValue, ScalarCalculation, SeriesCalculation,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn scalar() -> Result<()> {
    let expression = Expression::parse("1200 * log2(b / a)")?;
    let a = 1111.908652527544;
    let b = 1177.3150438526939;
    let record = expression.evaluate_record(&[("a", a), ("b", b)])?;
    let before = record.to_latex(6)?;
    assert_eq!(
        record.symbolic_latex(),
        r"1200 \cdot \log_{2}\left(\frac{b}{a}\right)"
    );
    assert_eq!(
        record.substituted_latex(),
        r"1200 \cdot \log_{2}\left(\frac{1177.3150438526939}{1111.908652527544}\right)"
    );
    assert_eq!(record.source(), "1200 * log2(b / a)");
    assert_eq!(record.bindings(), &[("a".into(), a), ("b".into(), b)]);
    assert!((record.value() - 98.95459223036794).abs() < 1e-9);
    let named = ScalarCalculation::new(
        "interval",
        "I",
        "Frequency interval",
        Some("cents"),
        expression,
    )?;
    let forward = named.evaluate(&[("a", a), ("b", b)])?;
    let reverse = named.evaluate(&[("a", b), ("b", a)])?;
    assert!((reverse.value() + forward.value()).abs() < 1e-9);
    assert_eq!(record.to_latex(6)?, before);
    println!(
        "Source: {}\nBindings: {:?}\nSymbolic: {}\nSubstituted: {}\nRaw: {}",
        record.source(),
        record.bindings(),
        record.symbolic_latex(),
        record.substituted_latex(),
        record.value()
    );
    println!(
        "Forward: {}\nReverse: {}",
        forward.to_latex(6)?,
        reverse.to_latex(6)?
    );
    let grouped =
        Expression::parse("a / (b / c)")?.evaluate_record(&[("a", 8.), ("b", 4.), ("c", 2.)])?;
    assert_eq!(grouped.value(), 4.);
    assert_eq!(grouped.source(), "a / (b / c)");
    println!("Grouping: {}", grouped.to_latex(2)?);
    Ok(())
}

fn sensor() -> Result<()> {
    let input = InputSource::new(
        "sensor",
        "v1",
        "sample",
        br#"[{"n":3,"v":6},{"n":1,"v":6},{"n":4,"v":9},{"n":2,"v":2}]"#,
    )?;
    let data = OrderedData::from_json(input, "", "n", Some(1))?;
    let series = SeriesCalculation::new(
        ScalarCalculation::new("reading", "r", "Reading", None, Expression::parse("a")?)?,
        vec![FieldBinding::current("a", "v")?],
    )?
    .evaluate(&data)?;
    for (threshold, count, mean) in [(4., 3, Some(7.)), (9., 0, None)] {
        let selected = series.filter(&Predicate::new(
            PredicateValue::Result,
            Comparison::Greater,
            PredicateValue::Constant(threshold),
        )?)?;
        assert_eq!(selected.count(), count);
        assert_eq!(selected.mean(), mean);
        if count == 3 {
            assert_eq!(
                selected
                    .rows()
                    .iter()
                    .map(|r| r.coordinate())
                    .collect::<Vec<_>>(),
                [1, 3, 4]
            );
            assert_eq!(selected.minimum().map(|r| r.coordinate()), Some(1));
            assert_eq!(selected.maximum().map(|r| r.coordinate()), Some(4));
            assert_eq!(selected.minimum().map(|r| r.original_index()), Some(1));
        } else {
            assert!(
                selected.first().is_none()
                    && selected.minimum().is_none()
                    && selected.maximum().is_none()
            );
        }
        println!(
            "Above {threshold}: count={} min={:?} max={:?} mean={:?}",
            selected.count(),
            selected.minimum().map(|r| r.coordinate()),
            selected.maximum().map(|r| r.coordinate()),
            selected.mean()
        );
        println!(
            "{}\n{}\n{}\n{}",
            selected.count_latex(),
            selected.minimum_latex(),
            selected.maximum_latex(),
            selected.mean_latex()
        );
    }
    Ok(())
}

fn document_means() -> Result<()> {
    let source = format!(
        "{}\n[select.reversed]\nfirst = \"threshold > interval\"\nsymbol = \"n_r\"\n",
        include_str!("part1/maths/ideal.toml")
    );
    let run = Document::parse("part1/maths/ideal.toml", &source)?.evaluate_generated(&[])?;
    let left = run.selection("first-below").ok_or("missing selection")?;
    let right = run.selection("reversed").ok_or("missing selection")?;
    let coordinates = |s: &mathscribe::DocumentSelection| {
        s.rows().iter().map(|r| r.coordinate()).collect::<Vec<_>>()
    };
    assert_eq!(coordinates(left), (17..=128).collect::<Vec<_>>());
    assert_eq!(coordinates(left), coordinates(right));
    let interval_mean = left.mean().ok_or("missing mean")?;
    assert!((interval_mean - 31.32604729470978).abs() < 1e-9);
    assert_eq!(right.mean(), Some(100.));
    println!(
        "Same {} matches. Interval-left mean: {interval_mean}; threshold-left mean: {:?}",
        left.rows().len(),
        right.mean()
    );
    Ok(())
}

fn main() -> Result<()> {
    scalar()?;
    sensor()?;
    document_means()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_records_and_grouping() -> Result<()> {
        scalar()
    }
    #[test]
    fn tied_and_empty_reductions() -> Result<()> {
        sensor()
    }
    #[test]
    fn document_predicate_left_means() -> Result<()> {
        document_means()
    }
}
````
