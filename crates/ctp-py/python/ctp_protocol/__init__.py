"""In process adapters. Keep each Session local to one trusted conversation."""
import argparse
import json
import sys
from ._native import Native, verify_receipt

class Session:
    def __init__(self, policy=""):
        self._ctx = Native(policy)

    def transform(self, text, mode="pack+shield"):
        return json.loads(self._ctx.transform(text, mode))

    def pack(self, text):
        return self.transform(text, "pack")

    def shield(self, text):
        return self.transform(text, "shield")

    def pipe(self, text):
        return self.transform(text)

    def unpack(self, envelope):
        return self._ctx.unpack(json.dumps(envelope, ensure_ascii=False))

    def unshield(self, text):
        return self._ctx.unshield(text)

    def messages(self, messages):
        def rewrite(value):
            if isinstance(value, str):
                return self.pipe(value)["payload"]
            if isinstance(value, list):
                return [rewrite(item) for item in value]
            if isinstance(value, dict):
                return {k: rewrite(v) for k, v in value.items()}
            return value
        return rewrite(messages)

    def openai(self, client, messages, **options):
        reply = client.chat.completions.create(messages=self.messages(messages), **options)
        return self.unshield(reply.choices[0].message.content)

    def anthropic(self, client, messages, **options):
        reply = client.messages.create(messages=self.messages(messages), **options)
        return self.unshield(''.join(p.text for p in reply.content if p.type == 'text'))

    def langchain(self, runnable, prompt, **options):
        reply = runnable.invoke(self.pipe(prompt)["payload"], **options)
        return self.unshield(reply if isinstance(reply, str) else reply.content)

def main():
    parser = argparse.ArgumentParser(description="Transform stdin with an ephemeral local CTP session")
    parser.add_argument("mode", choices=["pack", "shield", "pipe"], default="pipe", nargs="?")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    result = getattr(Session(), args.mode)(sys.stdin.read())
    sys.stdout.write(json.dumps(result) if args.json else result["payload"])
