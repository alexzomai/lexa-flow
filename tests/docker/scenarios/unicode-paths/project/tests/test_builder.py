import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src" / "report gen"))
import builder  # noqa: E402


class BuilderTest(unittest.TestCase):
    def test_reads_sales(self):
        self.assertEqual(len(builder.read_sales()), 5)

    def test_report_for_a_month(self):
        text = builder.report("2026-11")
        self.assertIn("Всего продаж: 3", text)
        self.assertIn("Выручка: 7535 руб.", text)


if __name__ == "__main__":
    unittest.main()
