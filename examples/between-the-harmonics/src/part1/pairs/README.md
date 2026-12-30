# Two partials, one key

Does crossing the semitone threshold mean both partials round to the same key?
The first repeated key occurs at {{#ms harmonics::first-repeated-key coordinate}}
and {{#ms harmonics::first-repeated-key next:partial}}. Both map to
{{#ms harmonics::first-repeated-key field:midi.name}}, MIDI
{{#ms harmonics::first-repeated-key field:midi.number}}. Their separation is
{{#ms harmonics::first-repeated-key result:interval}}.

```mathscribe,selection
calculation = "harmonics"
selection = "first-repeated-key"
```

```mathscribe,table
calculation = "harmonics"
caption = "The keyboard region, partials 20–24"
columns = ["coordinate", "field:midi.name", "field:midi.number", "column:interval"]
range = [20, 24]
```

The interval at 24 uses the frequency at 25, outside the displayed range.
At the default cutoff, the first qualifying pair starts at
{{#ms harmonics::first-below coordinate}} in the full series, outside this
viewport. The repeated MIDI pairs start at 22, 25, 28 and 30.
