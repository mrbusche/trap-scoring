import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from unittest.mock import patch

from openpyxl import Workbook

from comparison import main


class CompareReportsTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.comparison_dir = self.root / 'comparison'
        self.comparison_dir.mkdir()
        self.project = Path(__file__).parent.resolve()
        self.script = self.project / 'src' / 'comparison' / 'main.py'

    def workbook(self, name, sheet='Standings', value=42):
        path = self.root / name
        book = Workbook()
        book.active.title = sheet
        book.active['A1'] = value
        book.save(path)
        return path

    def run_comparison(self, *files):
        return subprocess.run(
            [sys.executable, str(self.script), *(str(file) for file in files)],
            cwd=self.comparison_dir,
            capture_output=True,
            text=True,
            encoding='utf-8',
            env={**os.environ, 'PYTHONIOENCODING': 'utf-8'},
            check=False,
        )

    def test_explicit_report_path(self):
        baseline = self.workbook('baseline.xlsx')
        report = self.workbook('rust-report.xlsx')
        result = self.run_comparison(baseline, report)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('RESULT: Files match', result.stdout)

    def test_automatic_report_selection_still_works(self):
        baseline = self.workbook('baseline.xlsx')
        self.workbook('league-data-current.xlsx')
        result = self.run_comparison(baseline)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('Auto-selected baseline file', result.stdout)

    @unittest.skipUnless(shutil.which('uv'), 'uv is required for the command integration test')
    def test_uv_command_uses_newest_report(self):
        self.workbook('original.xlsx')
        older = self.workbook('league-data-older.xlsx', value=41)
        newest = self.workbook('league-data-newest.xlsx')
        os.utime(older, (1_000_000_000, 1_000_000_000))
        os.utime(newest, (1_000_000_100, 1_000_000_100))
        result = subprocess.run(
            ['uv', 'run', '--no-sync', '--project', str(self.project), 'comparison'],
            cwd=self.comparison_dir,
            capture_output=True,
            text=True,
            encoding='utf-8',
            env={**os.environ, 'PYTHONIOENCODING': 'utf-8'},
            check=False,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('league-data-newest.xlsx', result.stdout)
        self.assertIn('RESULT: Files match', result.stdout)

    def test_sheet_mismatch_fails(self):
        baseline = self.workbook('baseline.xlsx')
        report = self.workbook('report.xlsx', sheet='Different')
        result = self.run_comparison(baseline, report)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Sheet mismatch detected', result.stdout)

    def test_missing_and_invalid_files_fail(self):
        baseline = self.workbook('baseline.xlsx')
        invalid = self.root / 'invalid.xlsx'
        invalid.write_text('not a workbook')
        for report in [self.root / 'missing.xlsx', invalid]:
            with self.subTest(report=report.name):
                result = self.run_comparison(baseline, report)
                self.assertNotEqual(result.returncode, 0)

    def test_different_values_fail(self):
        baseline = self.workbook('baseline.xlsx')
        report = self.workbook('report.xlsx', value=41)
        result = self.run_comparison(baseline, report)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('RESULT: Files are DIFFERENT', result.stdout)

    def test_sheet_parse_errors_fail(self):
        baseline = self.workbook('baseline.xlsx')
        report = self.workbook('report.xlsx')
        with (
            patch('comparison.main.pd.ExcelFile') as excel_file,
            patch('comparison.main.pd.read_excel', side_effect=ValueError('bad sheet')),
            redirect_stdout(StringIO()),
        ):
            excel_file.return_value.sheet_names = ['Standings']
            with self.assertRaises(SystemExit) as result:
                main.compare_excel_files(baseline, report)
        self.assertEqual(result.exception.code, 1)


if __name__ == '__main__':
    unittest.main()
