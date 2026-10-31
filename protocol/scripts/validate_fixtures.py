#!/usr/bin/env python3
import glob
import json
import sys

from jsonschema import Draft202012Validator

with open("schema/v1/message.schema.json", encoding="utf-8") as file:
    schema = json.load(file)

validator = Draft202012Validator(schema)
paths = sorted(glob.glob("fixtures/**/*.json", recursive=True))
if not paths:
    raise SystemExit("nenhum fixture encontrado")

for path in paths:
    with open(path, encoding="utf-8") as file:
        document = json.load(file)
    errors = sorted(validator.iter_errors(document), key=lambda error: list(error.path))
    if errors:
        print(f"{path}: {errors[0].message}", file=sys.stderr)
        raise SystemExit(1)

print(f"{len(paths)} fixtures ok")
