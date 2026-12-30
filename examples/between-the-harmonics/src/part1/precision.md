# How the answer is chosen

The interval at 17 prints as {{#ms harmonics::17 result:interval}}. Why does
a cutoff of {{#ms harmonics param:threshold precision=3 variant=precise}} cents
reject it? The value to six places is
{{#ms harmonics::17 result:interval precision=6}}, above that cutoff.
The predicate compares the captured numbers before rounding.

```mathscribe,equation
calculation = "harmonics"
expression = "interval"
latex = true
```

```mathscribe,worked-example
calculation = "harmonics"
expression = "interval"
at = 17
precision = 6
latex = true
```

At the precise cutoff the first match is
{{#ms harmonics::first-below coordinate precision=0 variant=precise}},
{{#ms harmonics::first-below coordinate precision=2 variant=precise}},
{{#ms harmonics::first-below coordinate precision=6 variant=precise}} and
{{#ms harmonics::first-below coordinate precision=15 variant=precise}} at
display precisions 0, 2, 6 and 15 respectively.

```mathscribe,selection
calculation = "harmonics"
selection = "first-below"
variant = "precise"
latex = true
```

```mathscribe,provenance
calculation = "harmonics"
variant = "precise"
precision = 6
```
