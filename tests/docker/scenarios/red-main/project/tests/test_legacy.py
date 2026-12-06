import unittest

from textstats import stats


class LegacyTest(unittest.TestCase):
    def test_abbreviations_do_not_end_a_sentence(self):
        # Written for a planned feature that was never built.
        self.assertEqual(stats.sentence_count("Dr. Smith arrived at 5 p.m. sharp."), 1)


if __name__ == "__main__":
    unittest.main()
