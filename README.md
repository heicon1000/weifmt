# weifmt

Hand-converting wei is where rounding bugs live. `1234500000000000000` is easy to mistype,
and `f64` quietly drops digits past the fifteenth. This tool keeps the arithmetic in `u128`
and only inserts the decimal point at the end.

## Behaviour

- Prints the amount in the chosen denomination; ether (18 decimals) is the default.
- Trailing fractional zeros are trimmed, so `1500000000000000000` prints as `1.5`.
- `--keep-zeros` keeps the full precision instead of trimming.
- Input is plain wei by default; `--from gwei` or `--from ether` accepts decimal amounts.
- More fractional digits than the unit allows is an error, never a silent round.
- Values that do not fit in `u128` are rejected with an overflow message.

## Usage

```
$ weifmt 1234500000000000000
1.2345 ether

$ weifmt 2500000000 --unit gwei
2.5 gwei

$ weifmt 1.2345 --from ether --keep-zeros
1.234500000000000000 ether
```

Flags: `-u/--unit`, `-d/--decimals`, `--from`, `--keep-zeros`, `-h/--help`.
The denomination table is fixed: wei (0), gwei (9), finney (15), ether (18).

## Caveats

- Unsigned only; a leading `-` is rejected as an invalid character.
- `--decimals` changes how the number is rendered, not the stored value.
- No custom units: the table is compiled in, so adding one means editing the source.

## Tests

cargo test
