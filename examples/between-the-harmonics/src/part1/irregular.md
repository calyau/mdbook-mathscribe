# Uneven observations

These synthetic readings have keys 2, 5 and 9. The input records are stored
in the order 9, 2, 5. With no declared step, the successor is the next
observed key in coordinate order.

```mathscribe,equation
calculation = "irregular"
expression = "ratio"
latex = true
```

At key {{#ms irregular::2 coordinate}}, the log ratio to its successor is
{{#ms irregular::2 result:ratio}} in log units. The calculation uses key 5
as the successor of 2. Key 9 has no successor.

```mathscribe,worked-example
calculation = "irregular"
expression = "ratio"
at = 2
latex = true
```

```mathscribe,table
calculation = "irregular"
caption = "Observed keys and available log ratios"
columns = ["coordinate", "field:value", "column:ratio"]
```

```mathscribe,provenance
calculation = "irregular"
```

Use the CLI commands in [Reading the evidence](evidence.html) to see the
original and ordered positions. Declaring step 1 for these keys fails
validation. The [evidence appendix](evidence.html)
describes the separate failure control.
