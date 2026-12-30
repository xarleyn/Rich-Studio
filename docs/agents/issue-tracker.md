# Задачи и PR форка

Рабочий репозиторий — `xarleyn/Rich-Studio`. В нём GitHub Issues отключены. Для локальной задачи используйте [шаблон](../../.github/ISSUE_TEMPLATE/agent-task.md) в описании работы. Если владелец поручил открыть PR, перенесите в него цель, критерии приёмки, область, пути и зависимости. Пишите по-русски.

## Выбор репозитория

В клоне с двумя удалёнными репозиториями GitHub CLI может выбрать upstream. Перед записью сверьте цель с поручением владельца и явно укажите форк через `--repo`. Список задач и PR проверяйте раздельно.

```sh
gh repo view xarleyn/Rich-Studio --json nameWithOwner,hasIssuesEnabled
gh pr list --repo xarleyn/Rich-Studio --state open
gh pr view <номер> --repo xarleyn/Rich-Studio --json number,title,body,labels,comments
```

[Правила форка](../../AGENTS.md) оставляют одобрение и слияние PR за человеком. Ревью проводит другой участник.

## Если владелец включит GitHub Issues

```sh
gh issue list --repo xarleyn/Rich-Studio --state open
gh issue view <номер> --repo xarleyn/Rich-Studio --json number,title,body,labels,comments,blockedBy
gh label list --repo xarleyn/Rich-Studio
```

Для публикации по поручению владельца используйте `gh issue create --repo xarleyn/Rich-Studio --title "…" --body-file <файл>`. Разбивайте большую задачу на подзадачи через `--parent`. Зависимости указывайте через `--blocked-by` и проверяйте перед началом работы. Для существующей задачи подойдут `gh issue edit`, `gh issue comment` и `gh issue close` с тем же `--repo`.

Если задача относится к общей карте работ, проверьте наличие метки `wayfinder:map` и родительской задачи. Выбирайте свободную подзадачу без открытых блокирующих зависимостей. При завершении укажите результат и ссылку на связанное изменение.
