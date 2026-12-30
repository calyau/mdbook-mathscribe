# Beyond the data

The C2 file supplies 33 observations and 32 adjacent intervals. Its final
observation has no following frequency. A generated formula can calculate
`(n + 1) / n` at 128 without a supplied successor.

```mathscribe,table
calculation = "harmonics"
caption = "Final supplied observation"
columns = ["coordinate", "field:frequency_hz"]
range = [33, 33]
```

```mathscribe,table
calculation = "ideal"
caption = "Ideal intervals at the upper bound"
columns = ["coordinate", "column:interval"]
range = [127, 128]
```

```mathscribe,worked-example
calculation = "ideal"
expression = "interval"
at = 128
latex = true
```

The separate successor formula asks for the next generated coordinate.
Its last usable coordinate is 127, because the generated input ends at 128.

```mathscribe,table
calculation = "successor"
caption = "Successor intervals at the upper bound"
columns = ["coordinate", "column:interval"]
range = [127, 128]
```

```mathscribe,worked-example
calculation = "successor"
expression = "interval"
at = 127
```

```mathscribe,provenance
calculation = "ideal"
```

```mathscribe,provenance
calculation = "successor"
```
