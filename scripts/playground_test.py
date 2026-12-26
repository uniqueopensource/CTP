from playwright.sync_api import sync_playwright
from pathlib import Path
import os
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CTP_TEST_CHROME'),headless=True)
    for w,h in [(1350,920),(390,844)]:
        page=browser.new_page(viewport={'width':w,'height':h})
        failures=[];external=[]
        page.on('pageerror',lambda err:failures.append(str(err)))
        page.on('request',lambda req:external.append(req.url) if req.url.startswith('http') else None)
        page.goto(Path('dist/web/ctp/index.html').resolve().as_uri())
        print(w,page.locator('#saved').inner_text(),failures)
        page.screenshot(path=f'target/view{w}.png',full_page=True)
        assert not failures
        assert page.evaluate('document.body.scrollWidth<=window.innerWidth')
        assert '[[EMAIL_1]]' in page.locator('#output').inner_text()
        assert '@ref:' in page.locator('#output').inner_text()
        page.click('#expand')
        assert '@ref:' not in page.locator('#output').inner_text()
        page.click('#restore')
        assert page.locator('#output').inner_text()==page.locator('#input').input_value()
        for value in ['json','html','code','table','privacy']:
            page.select_option('#sample',value)
            page.click('#restore')
            assert page.locator('#output').inner_text()==page.locator('#input').input_value()
        page.click('[data-mode=shield]')
        page.fill('#input','<script>alert(1)</script> a@b.test')
        assert '[[EMAIL_1]]' in page.locator('#output').inner_text()
        page.click('#clear')
        assert not page.locator('#output').inner_text() and not failures and not external
        page.close()
    browser.close()
    print('PASS offline desktop and mobile, all samples, restoration, clear and no network requests')
