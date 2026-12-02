// A later spec replaces a field without adding a block type. Show both changes in the current locale.
/** @param {import('./harness.mjs').Ctx} ctx */
export default async function ({ BASE, browser, check }) {
  for (const { lang, width, added, removed } of [
    { lang: 'ru', width: 1400, added: 'новое поле', removed: 'поле удалено' },
    { lang: 'en', width: 390, added: 'new field', removed: 'field removed' },
  ]) {
    const page = await browser.newPage({ viewport: { width, height: 900 } });
    try {
      await page.route('**/api/spec', async (route) => {
        const response = await route.fetch();
        const spec = await response.json();
        const common = { part: 'fields', file: 'js/html-export.js', where: 'BLOCK_FIELDS', kind: 'block', name: 'pullquote', type: 'InputRichBlockPullQuotation' };
        spec.gaps = [{ ...common, field: 'blocks', gone: false }, { ...common, field: 'text', gone: true }];
        await route.fulfill({ response, json: spec });
      });
      await page.goto(BASE + '/?lang=' + lang);
      await page.locator('#spec-badge.has-gaps').click();
      const dialog = page.locator('dialog[open]');
      const row = (name) => dialog.locator('li').filter({ has: page.getByText(name, { exact: true }) });
      const newField = await row('pullquote.blocks').innerText();
      const oldField = await row('pullquote.text').innerText();
      const fits = await dialog.evaluate((el) => el.getBoundingClientRect().right <= innerWidth && el.scrollWidth <= el.clientWidth + 1);
      check('Spec dialog distinguishes added and removed fields (' + lang + ')',
        newField.includes(added) && oldField.includes(removed) && fits, newField + ' / ' + oldField);
      await page.screenshot({ path: `test-results/ui/spec-field-gaps-${width}.png` });
    } finally { await page.close(); }
  }
}
