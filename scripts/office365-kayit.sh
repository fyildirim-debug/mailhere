#!/usr/bin/env bash
# Azure Cloud Shell (Bash) veya az login yapılmış bir makinede bir kez çalıştır.
# İstemci sırrı üretmez, yönetici onayı vermez, var olan kaydı değiştirmez.
set -euo pipefail

tenant=$(az account show --query tenantId -o tsv)
printf 'Etkin Entra dizini: %s\n' "$tenant"
existing=$(az ad app list --display-name Mailhere --query '[].appId' -o tsv)
if [[ -n "$existing" ]]; then
  printf 'Mailhere kaydı zaten var. Kimliği ve izinleri Entra üzerinden denetle:\n%s\n' "$existing" >&2
  exit 1
fi

# Exchange Online yetki kimliklerini etkin dizinden al.
exchange=00000002-0000-0ff1-ce00-000000000000
access=$(az ad sp show --id "$exchange" --query oauth2PermissionScopes -o json |
  jq -ce --arg id "$exchange" '
    [.[] | select(.isEnabled and (.value == "IMAP.AccessAsUser.All" or .value == "SMTP.Send"))
      | {id, type: "Scope"}] |
    if length == 2 then [{resourceAppId: $id, resourceAccess: .}]
    else error("Exchange Online IMAP ve SMTP izinleri bulunamadı") end')
# Telefonda anlık bildirim (Graph aboneliği) için yalnız ileti üst bilgisi.
graph=00000003-0000-0000-c000-000000000000
graph_access=$(az ad sp show --id "$graph" --query oauth2PermissionScopes -o json |
  jq -ce --arg id "$graph" '
    [.[] | select(.isEnabled and .value == "Mail.ReadBasic") | {id, type: "Scope"}] |
    if length == 1 then {resourceAppId: $id, resourceAccess: .}
    else error("Microsoft Graph Mail.ReadBasic izni bulunamadı") end')
access=$(jq -c --argjson g "$graph_access" '. + [$g]' <<<"$access")
read -r -p 'Bu dizinde Mailhere uygulaması oluşturulsun mu? [e/H] ' answer
[[ "$answer" == e ]] || exit 0

# Kişisel Microsoft hesapları da desteklendiği için jeton sürümü 2 olmalı.
body=$(jq -cn --argjson access "$access" '{
  displayName: "Mailhere",
  signInAudience: "AzureADandPersonalMicrosoftAccount",
  api: {requestedAccessTokenVersion: 2},
  publicClient: {redirectUris: ["http://127.0.0.1/"]},
  requiredResourceAccess: $access
}')
client=$(az rest --method POST --url https://graph.microsoft.com/v1.0/applications \
  --headers 'Content-Type=application/json' --body "$body" --query appId -o tsv)
[[ -n "$client" ]] || { echo "Kimlik alınamadı. Entra uygulama kayıtlarını kontrol et." >&2; exit 1; }
printf 'MAILHERE_MICROSOFT_CLIENT_ID=%s\n' "$client"
