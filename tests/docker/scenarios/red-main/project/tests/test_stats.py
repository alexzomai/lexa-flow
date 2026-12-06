import unittest

from textstats import stats


class StatsTest(unittest.TestCase):
    def test_word_count(self):
        self.assertEqual(stats.word_count("Don't panic. Really, don't."), 4)

    def test_sentence_count(self):
        self.assertEqual(stats.sentence_count("One. Two! Three?"), 3)


if __name__ == "__main__":
    unittest.main()
