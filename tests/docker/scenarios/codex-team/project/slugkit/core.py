import re


def slugify(text):
    """'Hello, World!' -> 'hello-world'. Characters outside a-z and 0-9 become hyphens."""
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
