import glob
import numbers
import os
import sys
import warnings
import zipfile

import pandas as pd
from python_calamine import CalamineError

# Suppress specific openpyxl warnings about unparseable headers/footers
warnings.filterwarnings('ignore', message='Cannot parse header or footer')


def normalize_squad_names(df, sheet):
    if sheet != 'Clean Data' or df.empty:
        return df

    columns = [column for column in df.columns if isinstance(df.at[0, column], str) and df.at[0, column] == 'SquadName']
    if not columns:
        return df

    def normalize(value):
        if isinstance(value, numbers.Real) and not isinstance(value, bool) and pd.notna(value):
            if isinstance(value, numbers.Integral) or float(value).is_integer():
                return str(int(value))
            return str(value)
        return value

    result = df.copy()
    for column in columns:
        result[column] = df[column].map(normalize).astype(object)
    return result


def normalize_standings_ties(df, sheet):
    if sheet in {'Individual-Ladies', 'Individual-Men'}:
        starts, width = range(1, df.shape[1], 4), 3
    elif sheet in {'Team-Intermediate', 'Team-Rookie', 'Team-Senior'}:
        starts, width = range(1, df.shape[1], 3), 2
    else:
        return df

    result = df.copy()
    for column in starts:
        if column + width > df.shape[1]:
            break
        scores = df.iloc[:, column + 1]
        start = 0
        while start < len(df):
            score = scores.iloc[start]
            if not isinstance(score, numbers.Real) or pd.isna(score):
                start += 1
                continue
            end = start + 1
            while end < len(df):
                next_score = scores.iloc[end]
                if not isinstance(next_score, numbers.Real) or pd.isna(next_score) or next_score != score:
                    break
                end += 1
            if end - start > 1:
                order = sorted(
                    range(start, end),
                    key=lambda row: tuple(
                        (type(value).__name__, str(value)) for value in df.iloc[row, column : column + width]
                    ),
                )
                for offset in range(width):
                    result.iloc[start:end, column + offset] = df.iloc[order, column + offset].to_numpy()
            start = end
    return result


def compare_excel_files(file1_path, file2_path):
    """
    Compares two Excel files.
    1. Checks structure/sheet names.
    2. Checks strict equality (same order).
    3. If strict equality fails, sorts data to check if content is identical.
    """

    if not os.path.exists(file1_path):
        print(f'Error: File not found -> {file1_path}')
        sys.exit(1)
    if not os.path.exists(file2_path):
        print(f'Error: File not found -> {file2_path}')
        sys.exit(1)

    print('--- Starting Comparison ---')
    print(f'File A: {file1_path}')
    print(f'File B: {file2_path}')
    print('---------------------------\n')

    try:
        xl1 = pd.ExcelFile(file1_path, engine='calamine')
        xl2 = pd.ExcelFile(file2_path, engine='calamine')
    except (OSError, ValueError, ImportError, zipfile.BadZipFile, CalamineError) as e:
        print(f'Critical Error reading Excel files: {e}')
        sys.exit(1)

    # Compare Sheet Names
    sheets1 = set(xl1.sheet_names)
    sheets2 = set(xl2.sheet_names)

    if sheets1 != sheets2:
        print('x Sheet mismatch detected!')
        only_in_1 = sheets1 - sheets2
        only_in_2 = sheets2 - sheets1
        if only_in_1:
            print(f'  - Sheets only in File A: {only_in_1}')
        if only_in_2:
            print(f'  - Sheets only in File B: {only_in_2}')
    else:
        print('✓ Sheet names match.')

    common_sheets = sheets1.intersection(sheets2)

    differences_found = sheets1 != sheets2

    for sheet in sorted(common_sheets):
        print(f"\nAnalyzing Sheet: '{sheet}'...")

        try:
            df1 = pd.read_excel(xl1, sheet_name=sheet, header=None)
            df2 = pd.read_excel(xl2, sheet_name=sheet, header=None)

            # Normalize "As of:" cells to ignore date differences
            df1 = df1.replace(to_replace=r'As of:.*', value='As of: IGNORED', regex=True)
            df2 = df2.replace(to_replace=r'As of:.*', value='As of: IGNORED', regex=True)
            df1 = normalize_squad_names(df1, sheet)
            df2 = normalize_squad_names(df2, sheet)
        except (OSError, ValueError, ImportError, KeyError, TypeError, zipfile.BadZipFile, CalamineError) as e:
            print(f"  x Error parsing sheet '{sheet}': {e}")
            differences_found = True
            continue

        # Compare Dimensions
        if df1.shape != df2.shape:
            print('  x Dimension mismatch:')
            print(f'    File A: {df1.shape[0]} rows, {df1.shape[1]} columns')
            print(f'    File B: {df2.shape[0]} rows, {df2.shape[1]} columns')
            differences_found = True
            continue

        # Strict Value Comparison (Order matters)
        if df1.equals(df2):
            print('  ✓ Identical (Order and Content match)')
        else:
            df1 = normalize_standings_ties(df1, sheet)
            df2 = normalize_standings_ties(df2, sheet)
            if df1.equals(df2):
                print('  ✓ Identical Content (Tied scores are ordered differently)')
                continue

            print('  ! Strict mismatch found. Checking if data is just sorted differently...')

            # Sort by all columns to align data
            # convert to string temporarily to avoid sorting errors with mixed types (int vs str)
            df1_sorted = df1.sort_values(by=df1.columns.tolist(), key=lambda col: col.astype(str)).reset_index(
                drop=True
            )
            df2_sorted = df2.sort_values(by=df2.columns.tolist(), key=lambda col: col.astype(str)).reset_index(
                drop=True
            )

            if df1_sorted.equals(df2_sorted):
                print('  ✓ Identical Content (Data matches, but sort order was different)')
            else:
                print('  x True content differences found.')
                differences_found = True

                try:
                    diff = df1_sorted.compare(df2_sorted, align_axis=0)

                    print('    First 10 differences (after aligning rows):')
                    print(diff.head(10).to_string())

                    if len(diff) > 10:
                        print(f'\n    ... {len(diff) - 10} more differences hidden.')
                except (ValueError, TypeError) as e:
                    print(f'    Could not generate detailed diff report: {e}')

    print('\n---------------------------')
    if differences_found:
        print('RESULT: Files are DIFFERENT.')
        sys.exit(1)
    else:
        print('RESULT: Files match (Content is identical).')
        sys.exit(0)


def main():
    file1 = sys.argv[1] if len(sys.argv) > 1 else '../original.xlsx'

    if len(sys.argv) > 2:
        file2 = sys.argv[2]
    else:
        search_pattern = os.path.join('..', 'league-data-*.xlsx')
        candidates = glob.glob(search_pattern)

        if not candidates:
            print(f"Error: No files matching '{search_pattern}' found.")
            sys.exit(1)

        try:
            file2 = max(candidates, key=os.path.getmtime)
            print(f'(Auto-selected baseline file: {file2})')
        except OSError as e:
            print(f'Error determining newest file: {e}')
            sys.exit(1)

    compare_excel_files(file1, file2)


if __name__ == '__main__':
    main()
