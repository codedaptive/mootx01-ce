import re

from slugify import slugify


def plan_slug(plan_text):
    """Slug of the first line that starts with `#` (a `#tag` line counts);
    `untitled-plan` when there is none or it slugs to nothing."""
    for line in plan_text.splitlines():
        match = re.match(r"\s*#+\s*(.+?)\s*#*\s*$", line)
        if match:
            return slugify(match.group(1)) or "untitled-plan"
    return "untitled-plan"
