Example program:

```
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
```

Working backwards, we want to find start values that lead to an end value of 2026. Working from the bottom up:

? + -359 = 2026 => ? = 2385

…and then we immediately hit our first conditional (`acc = 4769 - acc if acc < 2385`). The output of the conditional must be 2385, so the two values that could satisfy that condition are 2385 (conditional doesn't trigger) or 4769 - ? = 2385 => ? = 2384 (conditional does trigger).

Then we hit our second conditional (`acc = acc + -1 if acc < 2384`), and that has to produce EITHER 2384 or 2385. The scenarios there are:

| Desired output | Condition triggered? | Required input |
|----------------|----------------------|----------------|
| 2384| No | 2384 |
| 2384| Yes | 2385 |
| 2385 | No | 2385 |
| 2385 | Yes | 2386 |

…but two of those scenarios are impossible. An input 2386, for example, would NOT actually trigger the conditional, which is what would need to happen for us to get an output of 2385. Similarly, an input of 2385 wouldn't actually trigger the conditional needed to turn it into an output of 2384, but we'd still want 2385 as an input because the no-conditional-triggered case produces 2385, which is a desired output—just in a different scenario.

So the algorithm here seems to be:

1. For each desired output, propose the inputs that would lead to that output with and without the conditional
2. Test each proposed input against the conditional (or just evaluate the whole instruction) to see if it produces the desired output
