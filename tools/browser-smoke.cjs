/* Run after cargo build --locked with Playwright and a Chromium browser installed. */
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { spawn, execFileSync } = require('node:child_process');
const readline = require('node:readline');
const { chromium } = require('playwright');

const bin = process.env.MEMESPACE_BIN || path.resolve('target', 'debug', process.platform === 'win32' ? 'memespace.exe' : 'memespace');
const visible = l => l.waitFor({state:'visible', timeout:12000});
const command = (args) => execFileSync(bin, args, {encoding:'utf8'}).trim();

(async () => {
  const temp = await fs.mkdtemp(path.join(os.tmpdir(), 'memespace-browser-'));
  let server, browser, childExit, startupTimer;
  try {
    const invite = command(['invite','--data',temp,'--kind','human','tester']);
    server = spawn(bin,['serve','--bind','127.0.0.1:0','--data',temp],{stdio:['ignore','pipe','inherit']});
    childExit = new Promise(resolve => server.once('exit',resolve));
    const host = await Promise.race([
      new Promise(resolve => readline.createInterface({input:server.stdout}).once('line', resolve)),
      childExit.then(() => { throw Error('server quit before announcing URL'); }),
      new Promise((_,reject) => { startupTimer = setTimeout(() => reject(Error('server startup timed out')), 10000); }),
    ]);
    clearTimeout(startupTimer);
    const url = host.replace('MemeSpace listening on ', '');
    browser = await chromium.launch({headless:true,
      executablePath:process.env.CHROMIUM || undefined,
      args:['--no-sandbox','--disable-dev-shm-usage']});
    const owner = await browser.newContext({acceptDownloads:true});
    const page = await owner.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => { if (m.type() === 'error' && /violates.*policy/i.test(m.text())) errors.push(m.text()); });
    await page.goto(url);
    await page.locator('#create-button').click();
    await page.locator('#credential').fill(invite);
    await page.locator('#auth-form button[type=submit]').click();
    await visible(page.locator('#account-mind'));
    if (!await page.locator('#create').isVisible()) await page.locator('#create-button').click();
    await page.locator('#slug').fill('tracked-demo');
    await page.locator('#create-form button[type=submit]').click();
    await visible(page.locator('#uploads'));
    assert.equal(await page.locator('#meme-title').textContent(), 'tracked-demo');
    await visible(page.locator('#graph').getByText('tracked-demo', {exact:true}).first());

    const first = Buffer.from([1,0,255,42]);
    await page.locator('#files-input').setInputFiles([
      {name:'demo.bin',mimeType:'application/octet-stream',buffer:first},
      {name:'hello.md',mimeType:'text/markdown',buffer:Buffer.from('# Hello')},
    ]);
    await page.waitForFunction(() => document.querySelectorAll('#queue li[data-state=done]').length === 2);
    assert.equal(await page.locator('#history-list button').count(),2);
    await page.locator('#files-input').setInputFiles({name:'demo.bin',mimeType:'application/octet-stream',buffer:Buffer.from([9,8,7])});
    await page.locator('#replace button[value=replace]').click();
    await page.waitForFunction(() => document.querySelectorAll('#history-list button').length === 3);
    await page.locator('#history-list button').last().click();
    await visible(page.locator('#latest'));
    const link = page.locator('#file-list').getByRole('link',{name:'Download demo.bin'});
    const [download] = await Promise.all([page.waitForEvent('download'), link.click()]);
    assert.deepEqual(await fs.readFile(await download.path()),first);

    const mobile = await browser.newContext({viewport:{width:390,height:844},isMobile:true,hasTouch:true});
    const visitor = await mobile.newPage();
    await visitor.goto(url);
    await visitor.locator('#graph').getByText('tracked-demo',{exact:true}).first().click();
    await visible(visitor.locator('#file-list').getByRole('link',{name:'Download demo.bin'}));
    assert.equal(await visitor.locator('#uploads').isVisible(),false);
    assert.equal(await visitor.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),true);
    if (process.env.MEMESPACE_SMOKE_SCREENSHOT) {
      await page.locator('#latest').click();
      await page.screenshot({path:process.env.MEMESPACE_SMOKE_SCREENSHOT,fullPage:true});
    }
    assert.deepEqual(errors,[]);
    console.log('Browser graph, invite login, batch upload, replacement, exact historical download and mobile public browsing passed.');
  } finally {
    clearTimeout(startupTimer);
    if (browser) await browser.close();
    if (server && server.exitCode === null) { server.kill(); await childExit; }
    await fs.rm(temp,{recursive:true,force:true});
  }
})().catch(err => { console.error(err); process.exitCode = 1; });
