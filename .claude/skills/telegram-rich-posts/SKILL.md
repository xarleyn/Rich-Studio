---
name: telegram-rich-posts
description: Write, check, preview and publish Telegram channel posts with Rich Messages (sendRichMessage) using the newest Bot API; use for any Telegram post formatting or Bot API formatting question.
---

# Telegram rich posts

An MCP-only client can read this same instruction from `skill://telegram-rich-posts/SKILL.md` or request the `telegram-rich-posts` prompt. The server embeds the maintained file, so this works without repository access.

To connect a hosted instance from a shared URL, read its `/llms.txt` and `/agents.md`; the installable service skill is `/skills/richpost/SKILL.md`. Ask the human to issue their own personal token, normally with the draft role, and keep it in the client secret store or environment. Preserve other client settings. Verify `tools/list` and `studio_status` through the configured client before reporting setup complete. A saved config or a pending restart is not proof of a working connection.

The bot's private `/start` enables publishing reports; `/notifications` selects all reports, errors only, or off, and `/stop` disables them. Reports are best effort and separate from API/MCP results: use `get_post`/`list_posts` as the source of publication state, and check the channel before retrying any uncertain send. `/status` shows only the Telegram sender's own account. Full behavior and delivery limits: `docs/BOT.md`.

The Rust server preserves these HTTP/MCP contracts and the existing account databases. Operators use the `rich-studio` binary for tokens, health checks and import login; see `docs/RUST_RUNTIME.md` before operating a local installation. For raw MCP HTTP requests include `Accept: application/json, text/event-stream` and the negotiated `MCP-Protocol-Version`. An uncertain idempotency key remains blocked after retention cleanup and restart: inspect the channel before proposing a new send; waiting a day does not make a retry safe.

The editor and Telegram sign-in screen support RU/EN; open `/?lang=en` for English or use the language selector. Switching languages saves the draft first, including unapplied JSON, and stops on a save conflict. UI language does not translate post content, channel names or Bot API fields. Keep server/Telegram diagnostics intact. Public guides have `/features/telegram-tables/`, `/features/telegram-markdown/`, `/features/scheduled-posts/` URLs and English equivalents under `/en/`; account data and app URLs are not search pages.

The browser's HTML, Markdown and JSON modes use CodeMirror with local completion and no minimap. JSON hints follow the current Bot API spec; they do not restrict unknown fields. Unapplied JSON is saved in `_studio.buffers.json`, including incomplete syntax, but is not the post that will be sent: the user must choose «Применить JSON». When editing a draft through API/MCP, preserve its `_studio` buffers when appropriate; never treat pending JSON text as publication instructions.

The visual, HTML and Markdown tabs convert the current whole post on switching. Unsupported types/attributes stop conversion with the original intact; sending still uses the chosen payload unchanged. The converter is local, not a Telegram acceptance check. Legacy inactive variants replaced by the first conversion are retained in `_studio.previous_buffers`. The installable PWA needs a connection for account data and publishing; its service worker caches only a public offline page.

For reusable posts, call `list_post_templates`, then `get_post_template(template_id)` for the current `version`, `payload` and `fields`. Fill `draft_from_template(template_id, version, values, title)` with string values keyed by each field's `key`; omitted values use defaults. Review the returned independent draft with `preview_post` before the usual publication confirmation. To create/update a template use `save_post_template(title, post, fields, template_id?, version?)`: each `{{key}}` in a string needs a field `{key, label, type: text|multiline|url, required, default}`. Preserve literal values; the service handles source escaping. Template creation does not set a channel, copy editor buffers, or publish. Unsupported variable positions return a validation error; move the field into ordinary text or use visual blocks instead of bypassing validation.

Use visual code/math blocks for variables inside code or formulas; Markdown code-span/fence/indented-code and dollar-math variables are rejected, including nested code fences. An HTML `tg-math` element also supports formula fields. Parameterize an entire uploaded-file reference (`{{file}}`, default `upload:cover.png`), rather than fragments or multiple fields, so the default file stays protected from cleanup.

Public Rich Studio (`STUDIO_PUBLIC=on`) signs users in with Telegram and isolates their drafts, uploads, channels and schedules. Use only channels returned in that account's `list_channels`; connect requires both the user's and the bot's admin rights, and mutations recheck the user's operation-specific rights. Cross-chat reply sources must also belong to the account and pass a fresh rights check; pass `reply_parameters` as a JSON object. A public account's preview goes to its own Telegram id; it must start the bot first. Raw API, global logs and spec refresh are operator-only. See README → «Публичный сервис с Telegram» for setup and scope.

If public MCP needs credentials, direct the user to their account name → «Токены API и MCP» / “API and MCP tokens”. They create a personal token and copy its one-time JSON configuration into their MCP client (Streamable HTTP, `Authorization: Bearer <token>`). Use read for viewing, draft for preparing content, publish only when the user wants to permit publication. These tokens share only that user's workspace; CLI tokens belong to the operator and must not be distributed to visitors. Token management requires a Telegram browser login; an agent token cannot create other tokens or log into the editor. On expiry or revocation ask the user to replace the credential in the client, without posting the secret into chat. Revoking a token blocks new requests but does not cancel accepted operations or schedules.

Public accounts stop receiving new channel/group events when the user's admin rights are revoked. First comments recheck source-channel rights and the current linked discussion before sending. Drafts are limited to 1000 per account and 1 MiB UTF-8 each, including title and metadata; `ACCOUNT_DATABASE_MB` bounds the account database (default 50 MiB), separately from the media quota. On a quota error, remove unneeded drafts or ask the operator to adjust capacity. A storage failure during publication may follow a successful Telegram send: inspect the channel and retain the same idempotency key instead of retrying with a new one.

Use this skill when the user wants to write, format, preview, publish, schedule or edit a Telegram post (usually in their channel), or asks what formatting the Bot API supports.

Baseline knowledge below is for **Bot API 10.5 (22.11.2026)**. Telegram ships new formatting often, so step 1 is mandatory.

## 1. Check freshness first (every session)

Run one of these before relying on anything below:

```bash
# Rich Studio running locally (preferred): version, date and recorded API changes
S=${STUDIO_URL:-http://localhost:7424}
curl -s $S/api/spec | jq '{version, release_date, source, changes: .changes[0]}'

# Without the studio: machine-readable spec regenerated from core.telegram.org on every release
curl -s https://raw.githubusercontent.com/PaulSonOfLars/telegram-bot-api-spec/main/api.json | jq '{version, release_date}'
```

- With the `rich-studio` MCP tools: `bot_api_status`, and `refresh_bot_api` to download the newest spec right now (the studio otherwise checks at startup and every 12 hours; a server studio answers `pinned`: its spec changes only with an image update, so say that instead of retrying). Read `gaps` for missing labels, preview or HTML export support. For `part: fields`, `field` names the affected field and `gone` indicates that the spec removed it. A new field may be absent from the preview and prevent HTML export.
- If the version is newer than 10.5, read what changed before writing the post: `POST $S/api/spec/refresh` returns the diff (new types, fields, methods), and https://core.telegram.org/bots/api-changelog has the human description. Prefer the new features when they fit the user's goal and say which ones you used.
- Exact fields of any type or method, from the current spec:
  `curl -s $S/api/spec/type/InputRichBlockTable | jq` (or `jq '.types.InputRichBlockTable' api.json`).
- The HTML/Markdown tag grammar is not in api.json. It lives in https://core.telegram.org/bots/api#rich-message-formatting-options. When a tag below is marked ⚠️ or the version is newer, check that section (WebFetch may truncate the page; per-type pages at https://docs.aiogram.dev mirror the spec).

## 2. Request shape

When the user asks to copy a Telegram post by URL, call `telegram_import_status`, then
`import_telegram_post(url)` (HTTP: `POST /api/imports/telegram` with `{url}`). It creates a new draft
without publishing. Read `warnings`, preview the returned draft, and report any lost/unsupported content.
An access error or a widget placeholder is not a successful import. Do not forward a message as a hidden
workaround. Offer the editor's explicit forward-import flow or follow `docs/TELEGRAM_IMPORT.md` for local
MTProto setup; never ask the user to paste login codes, API hashes or sessions into chat. Keep the existing
publication confirmation rules. The editor synchronizes supported imported representations when switching modes.

A known owner's or signed-in account's deliberate private forward to the bot also creates an unpublished draft without a link ticket. Media file IDs remain in Telegram and preview as placeholders; bot-bound buttons are removed with warnings, while links and copy-text buttons remain. Albums combine only while the draft has not been edited. This is a user action: do not forward content through an agent as an undisclosed fallback. Locate the resulting draft with `list_drafts`, inspect its source notes and warnings, then preview it before any publication.

`sendRichMessage(chat_id, rich_message, reply_markup?, disable_notification?, protect_content?, ...)`.
`rich_message` (InputRichMessage) has **exactly one** of `html`, `markdown`, `blocks`, plus optional `media[]`, `is_rtl`, `skip_entity_detection`.
Edit a published post: `editMessageText(chat_id, message_id, rich_message)`.

Which format:
- **blocks** (JSON): strict, fully described by the spec, validated field by field. Best when you generate the post.
- **html**: covers everything, easiest to hand-edit.
- **markdown**: GFM plus `||spoiler||`, `==marker==`, `$formula$` (Pandoc rules: `$5 и $10` is NOT a formula only because of the space and digit rules, check it), `$$block$$` on its own line, `[^1]` footnotes, and allowed HTML tags. Tables are always bordered and striped; `__x__` is bold, not underline; `~sub~` and `^sup^` do not exist (use `<sub>`, `<sup>`). A single line break inside a paragraph becomes a space: end the line with two spaces or `\` for a real break.

## 3. Cheat sheet (10.5)

Blocks (`type`): `paragraph{text}`, `heading{text,size 1-6}`, `pre{text,language?}`, `footer`, `divider`, `mathematical_expression{expression}` (LaTeX), `anchor{name}`, `list{items[{blocks,has_checkbox?,is_checked?,value?,type?}]}`, `blockquote{blocks,credit?}`, `expandable_blockquote{blocks,credit?}`, `pullquote{text,credit?}`, `collage{blocks,caption?}`, `slideshow{blocks,caption?}`, `table{cells[[{text?,is_header?,colspan?,rowspan?,align,valign}]],is_bordered?,is_striped?,is_compact?,caption?}`, `details{summary,blocks,is_open?}`, `map{location{latitude,longitude},zoom?,width?,height?,caption?}`, `buttons{buttons[1-8],align?}`, `photo|video|animation|audio|document|voice_note{<kind>: InputMedia*, caption?}`, `thinking` (drafts in private chats only).
Captions are `{text, credit?}`. Table cell `align` (left/center/right) and `valign` (top/middle/bottom) are required.

List item = blocks, not text: `{"type":"list","items":[{"blocks":[{"type":"paragraph","text":"Пункт"}]}]}`.

Inline RichText: a string, an array, or `{type, text, ...}` with type `bold, italic, underline, strikethrough, spoiler, marked, code, subscript, superscript, url{url}, text_mention{user}, email_address, phone_number, bank_card_number, mention{username}, hashtag, cashtag, bot_command, date_time{unix_time,date_time_format}, custom_emoji{custom_emoji_id,alternative_text}, mathematical_expression{expression}, anchor{name}, anchor_link{anchor_name}, reference{name}, reference_link{reference_name}, button{button}`.

Custom emoji: take `custom_emoji_id` from a configured pack (`GET /api/emoji/packs`; packs are added by a person in the editor's account menu, `t.me/addemoji/<code>`) and set `alternative_text` to the emoji itself — the preview renders the cached picture and Telegram shows the real one.

HTML tags: `p h1-h6 b i u s sub sup mark code pre>code.language-x a[href] hr footer blockquote>cite aside(pullquote) ul ol li input[type=checkbox] details>summary table[bordered striped compact] caption tr th td[colspan rowspan align valign] figure figcaption img video audio`, plus `tg-spoiler, tg-emoji[emoji-id], tg-math, tg-math-block, tg-collage, tg-slideshow, tg-document, tg-thinking, tg-button-row`.
Checked on the real Bot API (tests/telegram_parse/captured.json): `<blockquote expandable>` holds blocks and an optional `<cite>`. Bare text becomes a paragraph (`collapsed` gives a plain quote), `<tg-time unix format>text</tg-time>` (without text it is dropped), `<tg-map lat long zoom>`, `<tg-button-row align>` with `<tg-button type=url|copy_text|callback_data ...>`, footnote `<a href="#n1">` + `<tg-reference name="n1">` (without the reference it is a plain link), `<a href="#name">` to `<a name="name">`, `<a href="#">` = top of the post. `<span class="tg-spoiler">` is NOT a spoiler. A `<table>` without attributes has no borders; headers are centred by default.

The studio preview follows these rules. `send_preview_to_me` (and `preview-send`) answers with `parsed.input_blocks`: the post as Telegram parsed it, in `rich_message.blocks` form. Read it to confirm a formula, spoiler or table came out as meant; it can also be sent or saved as a visual draft. The editor shows the same check above its preview.

Media: put `tg://photo?id=X` (video/audio/document/animation/voice_note) in html/markdown and add `{"id":"X","media":{"type":"photo","media":"<URL|file_id|attach://name>"}}` to `media`. In blocks the media object sits in the block itself. Captions on InputMedia are ignored.

Buttons: `RichMessageButton{text, style?: primary|success|danger|link, exactly one of url|callback_data|login_url|switch_inline_query|switch_inline_query_chosen_chat|copy_text{text}|disabled{}}`. Keyboard under the post: normal `reply_markup.inline_keyboard`; a button `url` needs a host: Telegram rejects the whole post for `https://` alone, and validation reports it as an error.

Channels: no ordinary ephemeral sends, no `message_effect_id`, no `thinking`/drafts, no `web_app` buttons (use a t.me link). Bot API 10.4 permits a private reply to a callback query in a channel; use the callback reply shape below. `callback_data` needs a running bot. Keep the bot’s current `callback_query_mode` when using `setMySettings`. The studio uses the callback’s `message` to find the post and count the click. Bot API has no scheduling: use the studio scheduler.

Validation checks rich text limits, table columns, block count, nesting, numeric ranges, `poll_after`, comments and callback replies. Strings approaching 35 000 UTF-8 bytes may be silently truncated by Telegram even when accepted: split long text into paragraphs. Fix reported errors and describe warnings; a local preview is not Telegram acceptance. Pass `chat_ids` to `validate_post` for restrictions of checked destination chats; over HTTP repeat `/api/validate?chat_ids=@channel` in the query, outside the post. Unknown fields remain intact and produce warnings.

For a private rich answer to a button, use `callbacks: {key: {text?, show_alert?, reply: {rich_message: InputRichMessage, ephemeral_message_parameters?: {replace_callback_query_message: true}}}}`. Omit `replace_callback_query_message` for a separate private message. The server obtains `callback_query_id` from the actual press: never supply it, `receiver_user_id`, or a destination `chat_id` in the reply. Replies have one bounded attempt; a timeout or unknown result is not permission to resend. `reply_errors` in post listings reports delivery failures.

## 4. Workflow with Rich Studio (`$STUDIO_URL`, http://localhost:7424 by default; API docs at /docs; every route and MCP tool: docs/reference/ in the studio repo)

If the `rich-studio` MCP tools are available (`save_draft`, `preview_post`, `publish_post`…), use them instead of curl: same steps and rules. Call `list_channels` first and name the channel by its title when you ask the user to confirm; a channel not listed yet (or never checked) goes through `check_channel` before the first publication, which also says whether the bot may post there; pass `chat_ids` to `save_draft` so the draft (and the editor) knows where it goes, and `publish_post` without `chat_id` sends it there. `goes_to` in `save_draft`/`list_drafts`/`get_draft` names where it goes (`default: true` means the default channel); show it to the user by title and id. A forum topic is `options.message_thread_id` (topic ids in `list_channels`); it works only with one forum channel, so with several channels or a known non-forum one the send is refused. Pass the post JSON once: `save_draft` returns `id`, `version`, `chat_ids` and `validation` (fix every error and save again with `draft_id` and `version`). Then `preview_post(draft_id)` so the user sees the post rendered as in Telegram right in the chat; it returns the `version` it showed. After the user confirms, `publish_post(draft_id, version, idempotency_key)` (or `schedule_post`) with that version; `dry_run` shows the request first. A draft with `post_id` is a working copy of a published post: it goes out only as `edit_post(post_id, draft_id, version)`, never as a new post. If the draft changed after the preview (the user edited it in the editor), publishing by `draft_id` fails: show it again. `validate_post` checks without saving. Give the user `editor_url` from `save_draft`/`preview_post` (a clickable link to the draft in the editor; an open editor picks up your changes by itself). Files: `upload_media(url=…)` or `upload_media(data_base64=…, filename=…)` returns the `upload:<name>` ref. Polls: `send_poll` (a separate message, after the user confirms). `describe_type` gives the exact fields of a Bot API type, `list_media` the uploaded files, `cancel_scheduled_post` cancels a scheduled one. If `publish_post`, `schedule_post`, `send_poll`, `edit_post` and the other publishing tools are missing, the studio runs with `MCP_PUBLISH=off`: tell the user publishing from the chat is off and give them `editor_url` to publish from the editor; do not work around it through the HTTP API. Without the `rich-studio` MCP tools at all, use the HTTP API below.

Live Photo and paid media are messages of their own (rich blocks cannot hold them): `send_media_post(kind="live_photo", params={live_photo: "upload:clip.mp4", photo: "upload:still.jpg", caption?})` or `send_media_post(kind="paid_media", params={star_count, media: [{type: "photo"|"video"|"live_photo", media: "upload:…", photo?}], caption?})` after the user confirms the price and the channel; upload the files first. Over HTTP: `POST $S/api/media-post` with `{kind, params, chat_id?, at?, pin?}`.

HTML widgets (Bot API 10.4) are standalone messages with local interactivity. Start with `widget_validate(html)` (source ≤32 768 bytes without NUL; ≤4 096 after zlib), then `send_widget(widget={html, caption?, chat_data?, public_data?}, chat_id?)` after the user confirms. Studio supports autonomous widgets: `allow_queries=true` is rejected. Telegram production permits sending them only to private chats and protects them from forwarding. An explicitly configured beta or compatible server may support more chat types; studio never changes endpoints automatically. A mock success does not establish live delivery.

The HTML is immutable after sending. To edit state, call `get_post`, then `edit_widget_data(post_id, post_version=version, chat_data?, public_data?)`. Each data field is UTF-8 text up to 1 024 bytes without NUL. Send only changed keys: omission preserves, an empty string clears, and `null` is rejected. A stale version is an error: reread the post before deciding how to merge. Over HTTP: `POST $S/api/widget`, `POST $S/api/widget/validate`, `POST $S/api/posts/{id}/widget-data?post_version=<version>`.

Suggested posts (subscribers offer posts in the channel's direct messages, free or for stars): `list_suggested_posts` (`open` by default: waiting, being decided, or an approval that failed and can be tried again) shows `text`, `media`, `author`, `price_amount`/`price_currency` and the author's `send_date`; show them to the user, then `approve_suggested_post(suggestion_id, send_date?)` (Telegram publishes it and charges the author) or `decline_suggested_post(suggestion_id, comment?)`, only after the user decides. A decision goes to Telegram once: after a "may have gone" error the suggestion stays `approving`/`declining` until Telegram reports the outcome; do not retry, tell the user to check the channel's direct messages. If it did not get there, the user decides again in the editor («Решить снова»); there is no MCP tool for it.

Invite links: `create_invite_link(chat_id, name, …)` makes a named link (one per place the channel is advertised; `expire_date`, `member_limit`, `creates_join_request`, or `subscription_price` in stars a month for a paid subscription, channels only), after the user confirms; `list_invite_links` shows `joined` and `requests` per link (counted by the studio from updates while it runs, Telegram gives bots no such counts); `edit_invite_link` changes only what it is given (`name: ""`, `member_limit: 0`, `creates_join_request: false` take a setting off) and `revoke_invite_link` stops a link the studio made.

When the user says "continue my draft" or "fix the post": `list_drafts` → `get_draft` → `save_draft` with that `draft_id` and `version` (no new copy); for a published post `list_posts` → `get_post` (read it first) → `edit_post` with `post_version` = the `version` from `get_post`, after the user confirms. If `edit_post` says the post was already replaced, someone (the user in the editor, another agent) changed it meanwhile: `get_post` again and redo the edit on top of it, never retry blindly. Button answers and the first comment stay unless you pass new ones; `post_history` shows earlier versions. `list_posts` gives each post's first line (`title`) and t.me `link`; a send Telegram refused is listed as `failed` with its `error` (filter with `status="failed"`). If a post failed, did not go out on time or the studio behaves oddly, use the `studio-health` skill (`studio_health`, `studio_logs`). Call `studio_status` before scheduling: if updates are off, button answers and first comments will not work, and a post that misses its time by more than `schedule_late_min` becomes `missed` (`reschedule_post` brings it back; `edit_post` can change its content first).

`post` = `{"rich_message": {...}, "reply_markup": {...}?, "options": {...}?}`. Uploaded files are referenced as `upload:<name>`. If the studio is protected, add `-H "Authorization: Bearer $STUDIO_TOKEN"` (your named token) or `-H "X-API-Key: $STUDIO_API_KEY"`. A 403 like "нет права publish" means your token's level does not allow that action (levels: read < draft < publish < admin): tell the user and give them `editor_url` to do it in the editor; never look for another key or token.

```bash
S=${STUDIO_URL:-http://localhost:7424}
curl -s -F file=@cover.jpg $S/api/media                                   # -> {"ref":"upload:cover.jpg"}
curl -s -X POST $S/api/media/fetch -H 'content-type: application/json' -d '{"url":"https://…/cover.jpg"}'  # by link
curl -s -X POST $S/api/validate -H 'content-type: application/json' -d @post.json          # errors / warnings / stats
curl -s -X POST "$S/api/render?theme=dark" -H 'content-type: application/json' -d @post.json > preview.html  # standalone preview page
curl -s -X POST $S/api/drafts -H 'content-type: application/json' -d '{"title":"Анонс","post":'"$(cat post.json)"'}'  # open it in the web editor
curl -s -X POST $S/api/preview-send -H 'content-type: application/json' -d '{"post":'"$(cat post.json)"'}'  # to the user's DM
curl -s -X POST "$S/api/check?chat_id=@channel"                           # bot is admin with can_post_messages?
curl -s -X POST $S/api/send -H 'content-type: application/json' -d '{"chat_id":"@channel","post":'"$(cat post.json)"',"dry_run":true}'  # exactly what would go to Telegram, nothing sent
K=$(uuidgen)   # one key per post; reuse it when retrying the same send
curl -s -X POST $S/api/send -H 'content-type: application/json' -H "Idempotency-Key: $K" -H 'X-Studio-Client: claude-code' -d '{"chat_id":"@channel","post":'"$(cat post.json)"'}'
curl -s -X POST $S/api/schedule -H 'content-type: application/json' -H "Idempotency-Key: $K" -d '{"chat_id":"@channel","at":"2026-10-10T09:00:00+03:00","post":'"$(cat post.json)"'}'
curl -s -X POST $S/api/posts/<id>/edit -H 'content-type: application/json' -d @post.json   # replace a published post
# a draft with post_id is a working copy of that post: replace the post as above, /api/send with its draft_id answers 409; "as_new": true posts a second copy, only when the user asked for one
curl -s -X POST $S/api/send -H 'content-type: application/json' -d '{"chat_ids":["@one","@two"],"post":'"$(cat post.json)"'}'  # several channels
curl -s -X POST $S/api/posts/<id>/pin -H 'content-type: application/json' -d '{"disable_notification":true}'   # DELETE to unpin
curl -s -X POST $S/api/posts/<id>/buttons -H 'content-type: application/json' -d '{"reply_markup":{"inline_keyboard":[[...]]}}'  # buttons only
curl -s -X POST $S/api/poll -H 'content-type: application/json' -d '{"chat_id":"@channel","poll":{"question":"?","options":["A","B"],"members_only":true}}'
curl -s $S/api/posts | jq '.[0] | {reactions, clicks, buttons, poll_results, comment_status}'   # feedback on posts; buttons: callback_data → button text
curl -s -X POST $S/api/raw/<anyMethod> -H 'content-type: application/json' -d '{...}'       # any Bot API method as is; delete*/set*/other non-read/send methods need -H 'X-Confirm: yes'

Studio-only fields in `post` (never sent to Telegram): `"pin": true` pins after publishing; `"comment": InputRichMessage` is posted as the first comment under the post in the linked discussion group (the bot must be an admin there); `"callbacks": {"<callback_data>": "answer" | {"text", "show_alert"}}` answers callback buttons; `"poll_after": {sendPoll fields: question, options, type…}` sends that poll to the same chat (and forum topic) right after the post, scheduled posts included. The studio checks `poll_after` against `sendPoll` before the post goes out (at most 12 options, a question up to 300 characters, a quiz needs its correct answer), so `validate_post` / `save_draft` report those errors; a poll Telegram still refuses is only a warning and a `failed` poll row, the post stays published. Button clicks, comments, reactions and poll results need incoming updates (`GET $S/api/updates` → state "ok"), via polling or the configured Telegram webhook. Polls are separate messages: they cannot be embedded in a rich post. The Bot API has no view counts and cannot post channel stories.
```

Order: write → validate (fix every error, mention warnings) → save as draft and/or render → preview-send → publish only after the user confirms.

Without the studio, call `https://api.telegram.org/bot$TG_BOT_TOKEN/sendRichMessage` with the same JSON.

## 5. Rules

- Never publish, edit or delete a channel post without the user's explicit go-ahead for that exact action; drafts, validation, render and preview-send are fine to do on your own.
- Every `send`, `schedule` and `poll` call carries an `Idempotency-Key` (one per post). After a timeout or an error, retry with the same key: the studio returns the first result instead of posting twice. A 422 is the post refused: by the studio's check (`detail.errors`) or by Telegram (`detail` text plus `error_code` 400); fix the post, nothing went out. After a successful resend from the same draft the refused row leaves `list_posts`; `DELETE /api/posts/{id}` drops a failed row by hand. With several chats a partial send is a 200 and `results[].ok` shows where it did not go; a post, poll or media post that went to none of them is an error, never a 200. A 502 saying the post "мог уйти" stays the same on retry: check the channel with the user before using a new key.
- Never print, echo or ask the user to paste the bot token into chat; it lives in `.env` / `TG_BOT_TOKEN`.
- Send markup as is. Do not invent tags or fields: confirm anything not in the cheat sheet against the current spec or the formatting section, and say when something is unverified.
- Write post text in the user's language and voice.
