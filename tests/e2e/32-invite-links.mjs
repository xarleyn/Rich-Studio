// invite links: a named link from the «Каналы» dialog, joins through it counted from chat_member
/** @param {import('./harness.mjs').Ctx} ctx */
export default async function ({ page, check, mockLog, push, until }) {
  // the list of links is empty until it has loaded, then holds the links or «Ссылок пока нет»
  const loaded = () => page.waitForFunction(() => document.querySelector('dialog[open] .links')?.textContent.trim(), null, { timeout: 8000 });
  await page.click('#btn-check');
  const links = page.locator('dialog[open] .channel', { hasText: '@kept_chan' }).getByRole('button', { name: 'Ссылки', exact: true });
  // A run of this file alone has no channel from the earlier channels scenario.
  if (!(await links.isVisible())) {
    await page.fill('dialog[open] input[placeholder="@канал или -100…"]', '@kept_chan');
    await page.getByRole('button', { name: 'Добавить и проверить' }).click();
  }
  await links.click();
  await loaded();
  const empty = await page.locator('dialog[open] .links').textContent();
  await page.fill('dialog[open] input[placeholder^="Название"]', 'Хабр');
  await page.fill('dialog[open] input[aria-label="Предел вступлений"]', '10');
  await page.locator('dialog[open] button', { hasText: 'Создать ссылку' }).click();
  // made in Telegram first, then the list is read again
  await page.waitForSelector('dialog[open] .invite-link code', { timeout: 8000 });
  const sent = (await mockLog()).filter((c) => c.method === 'createChatInviteLink').pop();
  const link = await page.locator('dialog[open] .invite-link code').textContent();
  await push({
    chat_member: {
      chat: { id: -1001, type: 'channel' }, from: { id: 7 }, date: Math.floor(Date.now() / 1000),
      old_chat_member: { status: 'left', user: { id: 7 } }, new_chat_member: { status: 'member', user: { id: 7 } },
      invite_link: { invite_link: link, creator: { id: 42 }, is_primary: false, is_revoked: false },
    },
  });
  // The dialog reads a snapshot. Wait for getUpdates to persist this link's join before reopening it.
  const counted = await until(() => page.evaluate(async (url) => {
    const response = await fetch('/api/invite-links');
    if (!response.ok) throw new Error(`GET /api/invite-links: HTTP ${response.status}`);
    const rows = await response.json();
    return rows.some((item) => item.invite_link === url && item.joined === 1);
  }, link), 20000);
  // the dialog shows the new count when opened again
  await page.keyboard.press('Escape');
  await links.click();
  await loaded();
  const row = await page.locator('dialog[open] .invite-link', { hasText: link }).textContent();
  await page.selectOption('dialog[open] select[aria-label="Вид ссылки"]', 'subscription');
  const priceShown = await page.locator('dialog[open] input[aria-label="Цена подписки"]').isVisible();
  const limitHidden = await page.locator('dialog[open] input[aria-label="Предел вступлений"]').isHidden();
  await page.selectOption('dialog[open] select[aria-label="Вид ссылки"]', 'invite');
  await page.screenshot({ path: 'test-results/ui/invite-links-1400.png' }).catch(() => {});
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({ path: 'test-results/ui/invite-links-390.png' }).catch(() => {});
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  check('Invite links: a named link is made and counts who joined',
    /Ссылок пока нет/.test(empty) && sent && sent.body.name === 'Хабр' && sent.body.member_limit === 10 && sent.body.chat_id === '@kept_chan'
      && counted && /вступили: 1\b/.test(row) && /Хабр/.test(row) && /до 10 человек/.test(row) && priceShown && limitHidden,
    JSON.stringify({ empty, sent: sent && sent.body, counted, row, priceShown, limitHidden }));
}
