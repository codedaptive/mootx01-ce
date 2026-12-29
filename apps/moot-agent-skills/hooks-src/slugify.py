import re


def slugify(text):
    """Lowercase, every run of non-alphanumerics to one `-`, trimmed."""
    slug = re.sub(r"[^a-z0-9]+", "-", str(text).lower()).strip("-")
    return slug
