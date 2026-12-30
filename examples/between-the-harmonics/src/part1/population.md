# Counting doublings

The observations arrive in the order 3, 1, 2. We compare logarithmic growth
per elapsed day. The counts are supplied teaching data.

```mathscribe,equation
calculation = "population"
expression = "growth"
latex = true
```

```mathscribe,equation
calculation = "population"
expression = "elapsed"
```

```mathscribe,equation
calculation = "population"
expression = "rate"
```

The first slow interval begins at sample {{#ms population::slow coordinate}}.
Its days are {{#ms population::slow field:day precision=0}} to
{{#ms population::slow next:day precision=0}}, and its counts are
{{#ms population::slow field:count precision=0}} to
{{#ms population::slow next:count precision=0}}. The rate is
{{#ms population::slow result:rate}}.

```mathscribe,worked-example
calculation = "population"
expression = "rate"
at = "slow"
precision = 6
latex = true
```

```mathscribe,selection
calculation = "population"
selection = "slow"
```

```mathscribe,table
calculation = "population"
caption = "Growth and elapsed time by starting sample"
columns = ["coordinate", "field:day", "field:count", "column:growth", "column:elapsed", "column:rate"]
precision = 6
```

At cutoff {{#ms population param:threshold precision=2 variant=cutoff}},
the selection has no match.

```mathscribe,selection
calculation = "population"
selection = "slow"
variant = "cutoff"
```

Doubling the scale gives rates of {{#ms population::1 result:rate variant=scaled}}
and {{#ms population::2 result:rate variant=scaled}}. The scale comparison starts again at the base cutoff {{#ms population param:threshold precision=2 variant=scaled}}. At this cutoff
there is no slow interval.

```mathscribe,selection
calculation = "population"
selection = "slow"
variant = "scaled"
```

```mathscribe,provenance
calculation = "population"
```

```mathscribe,provenance
calculation = "population"
variant = "scaled"
```

The file order is visible in [the trace instructions](evidence.html).
