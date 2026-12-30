# Spreadsheet comparison

From the `comparison` directory, run:

```sh
uv run comparison
```

This compares `../original.xlsx` with the most recently modified
`../league-data-*.xlsx` file. To override either or both paths, run
`uv run comparison path/to/original.xlsx path/to/report.xlsx`. With only the
first path supplied, the report is still selected automatically.