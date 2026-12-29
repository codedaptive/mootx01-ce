from plan_capture_data import PLAN_LOCATION
from plan_slug import plan_slug
from project_name import project_name


def plan_location(data, plan_text):
    return PLAN_LOCATION.format(project=project_name(data.get("cwd")),
                                slug=plan_slug(plan_text))
