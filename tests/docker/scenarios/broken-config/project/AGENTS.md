# tempconv

Temperature conversion, as a module and a command.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- `python3 -m tempconv <value> <from> <to>` prints the result with two decimals; a wrong call prints usage and exits with 2.
- Conversions are exact decimal arithmetic (`decimal.Decimal`), never floats.
- Standard library only. Commits: short imperative subject, no trailers.
