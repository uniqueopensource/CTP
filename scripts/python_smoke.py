from ctp_protocol import Session
s=Session()
x="🌤 a@b.test"
v=s.pipe(x)
assert s.unpack(v)==x and s.unshield(v["payload"])==x
assert s.messages([{"role":"user","content":x}])[0]["content"]=="🌤 [[EMAIL_1]]"
class Echo:
    def invoke(self, text):
        assert "a@b.test" not in text
        return text
assert s.langchain(Echo(),x)==x
print("PASS PyO3 wheel installation, round trip and local adapter")
