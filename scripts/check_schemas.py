"""Validate public schema definitions and any JSON envelopes given as paths."""
from pathlib import Path
from json import loads
import sys
from jsonschema import Draft202012Validator, FormatChecker
from referencing import Registry, Resource

def validator():
    registry = Registry()
    directory = Path(__file__).resolve().parents[1] / 'spec' / 'schemas'
    for path in sorted(directory.glob('*.json')):
        schema = loads(path.read_text(encoding='utf8'))
        Draft202012Validator.check_schema(schema)
        registry = registry.with_resource(schema['$id'], Resource.from_contents(schema))
    envelope = loads((directory / 'envelope.json').read_text())
    return Draft202012Validator(envelope, registry=registry, format_checker=FormatChecker())

if __name__ == '__main__':
    check = validator()
    for name in sys.argv[1:]:
        check.validate(loads(Path(name).read_bytes()))
    print('Validated three schemas and',len(sys.argv)-1,'envelopes')
