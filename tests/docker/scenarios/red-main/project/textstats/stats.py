import re

WORD = re.compile(r"[0-9A-Za-z\u0400-\u04FF']+")


def words(text):
    return [w.lower() for w in WORD.findall(text)]


def word_count(text):
    return len(words(text))


def sentence_count(text):
    return len([s for s in re.split(r"[.!?]+", text) if s.strip()])
