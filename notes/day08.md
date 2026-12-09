# Day 8

Given a position in a potentially infinite password string, how do figure out the "source" position for an arbitrary index?

Maybe we can think of the password string as being broken into "generations" after the seed. From the example, if the seed is `abcde`, then we can call the seed itself "generation 0." Also borrowing from the example, then the "generations" are:

```
abcdeacbedccaedebcaecdebca
00000 22   4444     666666
     1  333    55555
```

We can special-case the seed, then work with a position's offset to find its generation.

| Offset   | Generation |
|----------|------------|
| 1        | 1          |
| 2–3   | 2          |
| 4–6   | 3          |
| 7–10  | 4          |
| 11–15| 5|
| 16–21 | 6 |

From [Wikipedia](https://en.wikipedia.org/wiki/Triangular_number#Triangular_roots_and_tests_for_triangular_numbers), we can get the "triangular root" of a number with: `n = (sqrt(8x + 1) - 1) / 2`. Applying that to a few specific values, we get:

| x | Triangle root |
|---|---------------|
| 1 | 1 |
| 2 | 1.561552813 |
| 3 | 2 |
| 4 | 2.372281323 |
| 5 | 2.701562119 |
| 6 | 3 |
| 7 | 3.274917218 |
| 8 | 3.531128874 |

So we can kinda work with that, but it's not quite right. It's also floating point-y, which doesn't "feel" great. What happens if we go to `isqrt` instead of `sqrt` and do integer division?

|x | Triangle root (`isqrt`)   |
|--|---------------------------|
|1 | 1 |
|2 | 1 |
|3 | 2 |
|4 | 2 |
|5 | 2 |
|6 | 3 |
|7 | 3 |
|8 | 3 |
|9 | 3 |
|10 | 4 |

This mooooostly works, but there's an off-by-one issue. If we call the first position past the end of the seed "offset 0," though, everything works out. So, cool:

```rust
let generation = (((8 * offset) + 1).isqrt() - 1) / 2;
```

So now we can:

- Get the generation of an arbitrary character in the password
- Find the start of the "source window" for that generation
- Find the position of the character within that window

…and that should be all we need.
