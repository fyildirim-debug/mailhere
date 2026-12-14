; Mailhere kurucu kancaları (Tauri NSIS şablonu çağırır).
;
; Uygulama her açılışta e-posta bağlantılarının (mailto:) işleyici kaydını
; HKCU altına yazar (src-tauri/src/default_mail.rs). Kaldırılınca bu kayıtlar
; silinir; yoksa Windows'un "Varsayılan uygulamalar" listesinde çalışmayan bir
; Mailhere girdisi kalırdı. Güncellemede (kaldırıcı /UPDATE ile çalışır)
; dokunulmaz: yeni sürüm ilk açılışta kaydı zaten tazeler.

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegKey HKCU "Software\Classes\Mailhere.Url.mailto"
    DeleteRegKey HKCU "Software\Mailhere\Capabilities"
    DeleteRegKey /ifempty HKCU "Software\Mailhere"
    DeleteRegValue HKCU "Software\RegisteredApplications" "Mailhere"
  ${EndIf}
!macroend
