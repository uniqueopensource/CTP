"""Exercise the released Chrome extension in a temporary profile with offline fixtures."""
import hashlib
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile
from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
SUMS = {name: digest for digest, name in
        (row.split() for row in (ROOT/'reports/SHA256SUMS').read_text().splitlines())}
SITES = [
    'https://chatgpt.com/', 'https://claude.ai/', 'https://gemini.google.com/',
    'https://www.perplexity.ai/', 'https://perplexity.ai/', 'https://github.com/'
]

def check(path):
    assert hashlib.sha256(path.read_bytes()).hexdigest() == SUMS[path.name], path.name
    with ZipFile(path) as z:
        assert not z.testzip()
        manifest = json.loads(z.read('manifest.json'))
        assert manifest['version'] == '0.1.0' and manifest['manifest_version'] == 3
        assert set(manifest['permissions']) == {'storage', 'clipboardWrite'}
        assert set(manifest['content_scripts'][0]['matches']) == {x+'*' for x in SITES}
        assert all(icon in z.namelist() for icon in manifest['icons'].values())
    print('PASS digest and Manifest V3', path.name)

def fixture(route):
    if route.request.url not in SITES or route.request.resource_type != 'document':
        route.abort()
        return
    route.fulfill(status=200,content_type='text/html',body="""<!doctype html>
      <title>Offline test</title><body style="padding:280px 140px">
      <textarea aria-label="Prompt" style="width:630px;height:170px"></textarea>""")

def test_extension(folder):
    for name in ['chrome','edge','firefox']:
        check(folder/f'ctp-{name}.zip')
    assert SUMS['ctp-chrome.zip'] == SUMS['ctp-edge.zip']
    with TemporaryDirectory() as tmp, sync_playwright() as pw:
        ext = Path(tmp)/'extension'
        with ZipFile(folder/'ctp-chrome.zip') as z:
            z.extractall(ext)
        ctx = pw.chromium.launch_persistent_context(
            str(Path(tmp)/'profile'),channel='chromium',headless=True,offline=True,
            executable_path=os.environ.get('CTP_TEST_CHROME'),
            args=[f'--disable-extensions-except={ext}',f'--load-extension={ext}'])
        try:
            ctx.route('**/*', fixture)
            page = ctx.pages[0]
            page.set_default_timeout(7000)
            for url in SITES:
                page.goto(url)
                editor = page.locator('textarea')
                host = page.locator('html > div')
                expect(host).to_be_visible()
                editor.focus()
                host.click()
                page.keyboard.press('Tab')
                page.keyboard.insert_text('Email demo@example.test twice demo@example.test')
                page.keyboard.press('Tab')
                page.keyboard.press('Enter')
                expect(editor).to_have_value('Email [[EMAIL_1]] twice [[EMAIL_1]]')
                print('PASS offline composer and repeated placeholder',url)
        finally:
            ctx.close()

if __name__ == '__main__':
    test_extension(Path(sys.argv[1]))
