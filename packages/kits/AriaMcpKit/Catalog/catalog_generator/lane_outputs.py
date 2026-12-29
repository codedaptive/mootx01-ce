from .layout import GENERATED_DIR, LANES, SWIFT_DIR
from .render_json import render_json
from .render_swift import render_swift


def lane_outputs(headers, definitions):
    outputs = {}
    for lane, (swift_lane, constant) in LANES.items():
        operations = sorted(
            ({key: value for key, value in definition.items() if key != "lanes"}
             for definition in definitions if lane in definition["lanes"]),
            key=lambda operation: (operation["name"].encode("utf-8"), operation["identity"].encode("utf-8")),
        )
        if not operations:
            continue
        data = render_json({**headers.get(lane, {}), "operations": operations})
        outputs[f"{GENERATED_DIR}/{lane}.json"] = data
        outputs[f"{SWIFT_DIR}/AriaCatalog+{swift_lane}.swift"] = render_swift(constant, data)
    return outputs
