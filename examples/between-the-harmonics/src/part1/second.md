# The C2 interval

The first two partials less than {{#ms harmonics param:threshold precision=0}} cents
apart are {{#ms harmonics::first-below coordinate}} and
{{#ms harmonics::first-below next:partial}}. Their separation is
approximately {{#ms harmonics::first-below result:interval}}.

The first two consecutive partials that round to the same piano key are
{{#ms harmonics::first-repeated-key coordinate}} and
{{#ms harmonics::first-repeated-key next:partial}}. Both map to
{{#ms harmonics::first-repeated-key field:midi.name}}
(MIDI note {{#ms harmonics::first-repeated-key field:midi.number}}).

## Compare a narrower threshold

At {{#ms harmonics param:threshold precision=0 variant=narrow}} cents, the
first qualifying partial is {{#ms harmonics::first-below coordinate variant=narrow}}.
Its interval is {{#ms harmonics::first-below result:interval variant=narrow}}.
The default threshold remains {{#ms harmonics param:threshold precision=0}} cents.
At the fixed coordinate 17 the interval is
{{#ms harmonics::17 result:interval}}, regardless of which threshold we select.

The nested MIDI number at partial 22 is {{#ms harmonics::22 field:midi.number}}.
For the selected first-below pair, the interval to six decimal places is
{{#ms harmonics::first-below result:interval precision=6}}.

The calculation uses the supplied C2 series and its next frequency in
coordinate order.

```mathscribe,equation
calculation = "harmonics"
expression = "interval"
```
