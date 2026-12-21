# Office 365 ve kişisel Outlook girişi

Mailhere 0.13.1 ve sonraki sürümlerde masaüstü ve Android, [aynı genel istemci kimliğini](../crates/mh-oauth/microsoft-client-id.txt) kullanır. Bu kimlik uygulamayı Microsoft’a tanıtır. Tek başına posta kutusuna erişim sağlamaz. Kullanıcı sistem tarayıcısında oturum açar ve uygulama PKCE ile yetkilendirme kodunu doğrular.

## Başka bir yayıncı için tek seferlik kayıt

Uygulama yayıncısı, uygulama kaydetme yetkisi olan hesabıyla kendi Microsoft Entra dizininde bir kayıt oluşturur. Son kullanıcıların uygulama kaydı açması gerekmez.

1. [Azure Cloud Shell](https://shell.azure.com/) üzerinde Bash seçip [kayıt betiğini](../scripts/office365-kayit.sh) yükle ve `bash office365-kayit.sh` çalıştır. Yerel Azure CLI ve jq ile de `az login --allow-no-subscriptions` sonrasında `bash scripts/office365-kayit.sh` çalışır. Ekrandaki dizin kimliğini kontrol et.
2. Alternatif olarak [Entra uygulama kayıtlarında](https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade) Mailhere için tüm kuruluş dizinlerini ve kişisel Microsoft hesaplarını destekleyen bir kayıt aç. Mobil ve masaüstü uygulamaları için dönüş adresi `http://127.0.0.1/` olmalı. Portal HTTP ile IP adresini kabul etmezse Microsoft Graph bildiriminde `publicClient.redirectUris` alanına ekle. Uygulama her seferinde rastgele bir yerel port açar. Web veya SPA platformu seçme.
3. Entra’da devredilmiş posta izinlerini doğrula (`IMAP.AccessAsUser.All`, `SMTP.Send`). Girişte ayrıca `openid email profile offline_access` istenir. Kurumun izin politikasına göre yönetici onayı gerekebilir. İstemci sırrı oluşturma.
4. Telefonda anlık bildirim için Microsoft Graph'ın `Mail.ReadBasic` temsilci iznini ekle ve kuruluş için yönetici onayı ver (API izinleri → İzin ekle → Microsoft Graph → Temsilci → `Mail.ReadBasic` → "… için yönetici onayı ver"). Mailhere bu izinle yalnız gelen kutusuna abonelik kurar; posta IMAP'ten okunmaya devam eder. Yeniden giriş gerekmez: izin beklenirken uygulama 30 dakikada bir yeniden dener (açılışta ve Microsoft ile yeniden girişte hemen). İzin yoksa bildirim IMAP IDLE ile gelir. Kişisel Outlook.com hesaplarında yönetici onayı olmadığından itme kurulmaz.
5. Farklı bir kayıt kullanmak için **Application (client) ID** değerini hem mailhere hem mailheremobile deposunda Settings → Secrets and variables → Actions altında `MAILHERE_MICROSOFT_CLIENT_ID` adıyla tanımla. Object ID veya Tenant ID kullanma. İki uygulamayı da yeniden derle. Eski kurulumlara otomatik olarak eklenmez.

Derleme değişkeni boş veya tanımsızsa paketle gelen kimlik kullanılır. Geliştirme derlemesinde kimliği değiştirmek için ortam değişkenini ayarlayıp `pnpm tauri dev` çalıştır. Yayın derlemeleri yalnızca derleme anında verilen kimliği kullanır. Tarayıcıda `pnpm dev` sahte arka uç kullanır, canlı giriş yapmaz.

## Cihazda doğrulama

- Hesap ekle → Office 365 → Microsoft ile devam et. Adres yazılmadığında Microsoft hesap seçicisi açılır. İş ve okul hesapları `organizations`, kişisel Outlook seçeneği `common` uç noktasını kullanır.
- Sistem tarayıcısında MFA ve izni tamamla. Android'de Mailhere'ye geri dön. Gösterilen adresi doğrula ve hesabı ekle. Yeniden giriş aynı Microsoft hesabının oturumunu yeniler.
- Gelen postayı, gönderimi ve uygulamayı yeniden açtıktan sonra eşitlemeyi dene. Posta kutusunda IMAP ve OAuth ile SMTP AUTH erişimi kurumca desteklenmelidir. Kurum ilkeleri engelliyorsa yöneticinle görüş.
- İzni reddetme, geri dönme, zaman aşımı ve tekrar giriş akışlarını dene. Uygulama parolası istenmemeli.

[Microsoft dönüş adresi kuralları](https://learn.microsoft.com/en-us/entra/identity-platform/reply-url) · [Exchange Online OAuth izinleri](https://learn.microsoft.com/en-us/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth)
