"""Exercise the built content script on an offline local prompt fixture."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CTP_TEST_CHROME'),headless=True)
    page=browser.new_page()
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.set_content('<textarea id="prompt" style="margin:300px;width:500px;height:150px"></textarea>')
    page.add_script_tag(content="""window.mockStats={};window.chrome=window.chrome||{}
    window.chrome.storage={local:{get:async()=>mockStats,set:async v=>Object.assign(mockStats,v)}}
    Object.defineProperty(navigator,"clipboard",{value:{writeText:async s=>window.copied=s}})
    """)
    # Make the test component accessible to Playwright. Packaged code uses a closed root.
    code=Path('dist/browser/content.js').read_text().replace('mode: "closed"','mode: "open"')
    page.add_script_tag(content=code)
    page.locator('#prompt').focus()
    assert not errors,errors
    page.locator('#open').click()
    page.locator('div textarea').fill('Email team@example.test')
    assert page.locator('mark').first.inner_text()=='[[EMAIL_1]]'
    page.locator('#insert').click()
    assert page.locator('#prompt').input_value()=='Email [[EMAIL_1]]'
    assert page.evaluate('mockStats.masked')==1
    page.locator('#open').click()
    page.locator('div textarea').fill('Ask [[EMAIL_1]]')
    page.locator('#copy').click()
    assert page.evaluate('window.copied')=='Ask team@example.test'
    assert not errors
    browser.close()
    print('PASS browser composer, preview, masked insert, counters and clipboard with simulated APIs')
