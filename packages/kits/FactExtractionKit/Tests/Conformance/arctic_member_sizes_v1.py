"""Write the shared Arctic graph selection and padding vectors.

Run from this directory: python3 arctic_member_sizes_v1.py
"""
import json


def case(name, lengths, count):
    tokens = [101] + [42] * (count - 2) + [102]
    length = next((size for size in lengths if size >= count), None)
    return {
        "name": name, "lengths": lengths, "tokens": tokens, "pad_token_id": 7,
        "length": length,
        "ids": tokens + [7] * (length - count) if length is not None else None,
        "mask": [1] * count + [0] * (length - count) if length is not None else None,
    }


cases = [
    case("single_minimum", [512], 3),
    case("single_exact", [512], 512),
    case("single_over", [512], 513),
    case("multiple_minimum", [512, 2048], 3),
    case("multiple_first_exact", [512, 2048], 512),
    case("multiple_next", [512, 2048], 513),
    case("multiple_last_exact", [512, 2048], 2048),
    case("multiple_over", [512, 2048], 2049),
    case("small_minimum_exact", [3, 8], 3),
    case("small_next", [3, 8], 4),
    case("small_last_exact", [3, 8], 8),
    case("small_over", [3, 8], 9),
]
with open("arctic_member_sizes_v1.json", "w") as output:
    json.dump({"schema": "arctic_member_sizes_v1", "cases": cases}, output, indent=2)
    output.write("\n")
