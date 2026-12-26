<p align="center"><img src="packages/oneclient_app/icons/128x128@2x.png" width="128" alt="Hıyar Client logosu"></p>

<h1 align="center">Hıyar Client</h1>

<p align="center">Salatalık temalı, Türkçe ve özelleştirilebilir Minecraft: Java Edition launcher'ı</p>

<p align="center"><a href="https://github.com/mummilika/HiyarClient/releases/latest/download/HiyarClient-windows.zip"><b>⬇️ Windows için indir (v1.0.0)</b></a></p>

> Minecraft: Java Edition'ı satın almış olman gerekir. Hıyar Client resmi bir Minecraft ürünü değildir;
> Mojang, Microsoft veya Polyfrost ile bağlantılı değildir ve onlar tarafından onaylanmamıştır.

## Kurulum

1. Yukarıdaki bağlantıdan `HiyarClient-windows.zip` dosyasını indir ve ayıkla. 64 bit Windows gerekir, kurulum yoktur.
2. `HiyarClient.exe` dosyasını aç. "Windows kişisel bilgisayarınızı korudu" uyarısı çıkarsa dosya bu sayfadan indiyse
   **Ek bilgi → Yine de çalıştır** de. Dosya dijital olarak imzalı olmadığı için bu uyarı çıkabilir.
3. İlk açılıştaki hesap adımını **İleri** ile geç.
4. Bir sürüm seç, **Kullanıcı adı** kutusunu doldur ve **Oyna**'ya bas.

Dosyanın SHA-256 değeri ve eski sürümler [sürümler sayfasında](https://github.com/mummilika/HiyarClient/releases).
Exe, bu depodaki kaynaktan [GitHub Actions](.github/workflows/yayinla.yml) ile derlenir.

## Özellikler

- **Kullanıcı adıyla oynama.** Kutuya ne yazarsan oyuna o adla girersin.
- **Mod paketleri ve mod arama** (Modrinth, CurseForge).
- **Özelleştirme:** temalar, renkler, yazı tipi, arka plan, launcher adı, arayüz boyutu.
- **Kendi hesap sunucun (isteğe bağlı).** E-posta ve şifreyle giriş yalnızca bir hesap sunucusu ayarlanmışsa çalışır.
  Bu sürümle hazır bir sunucu gelmez.
- **PolyPlus yok**, hata bildirimi ve Discord durumu kapalı.

Yalnızca `online-mode=false` olan sunuculara girilir. Microsoft doğrulaması isteyen sunucular (ör. Hypixel) kabul etmez.

## Özelleştirme

**Ayarlar → Görünüm** sayfasında:

- hazır temalar, tema düzenleyici, temaları içe ve dışa aktarma, vurgu rengi, yazı tipi, köşe yuvarlaklığı
- launcher'ın adı, arka plan (salatalıklar, sürüm resmi veya kendi resmin) ve karartması, arayüz boyutu (%70-%160)
- açılış sayfası, sürüm kartlarının boyutu
- sürüm kartlarını, Sürümler, Keşfet ve bildirim düğmelerini gizleme

## Derleme

[Rust](https://rustup.rs) gerekir. Linux'ta ayrıca `libgtk-3-dev`, `libssl-dev`, `libxdo-dev`,
`libayatana-appindicator3-dev`, `libfontconfig1-dev`, `libgl-dev`, `libegl-dev`, `libgles-dev`,
`libwayland-dev` kurulu olmalı.

```bash
git clone https://github.com/mummilika/HiyarClient
cd HiyarClient
cargo build --release -p oneclient_app
# Çıktı: target/release/oneclient_app (Windows'ta oneclient_app.exe)
```

Derlerken verebileceğin ortam değişkenleri (hiçbiri zorunlu değil):

| Değişken | Ne yapar |
|---|---|
| `ACCOUNT_SERVER_URL` | Hazır gelen hesap sunucusu adresi. Verilmezse `http://127.0.0.1:8090` |
| `LAUNCHER_DISCORD_CLIENT_ID` | Kendi Discord uygulaman. Verilmezse Discord durumu kapalı |
| `LAUNCHER_SENTRY_DSN` | Kendi Sentry adresin. Verilmezse hata bildirimi kapalı |
| `LAUNCHER_UPDATE_ENDPOINT`, `LAUNCHER_UPDATE_PUBKEY` | Kendi güncelleme sunucun. Verilmezse otomatik güncelleme kapalı |

## Hangi adreslere bağlanır

| Adres | Neden |
|---|---|
| Hesap sunucun | Yalnızca hesap kullanırsan |
| `*.mojang.com`, `*.minecraft.net` | Oyun dosyalarını indirmek için. Launcher giriş veya hesap bilgisi göndermez; giriş adresleri koddan silindi |
| `meta.polyfrost.org`, `data-v2.polyfrost.org` | Sürüm ve hazır mod paketi listeleri |
| `translations.r2.polyfrost.org`, `status.polyfrost.org` | Topluluk çevirileri ve servis durumu |
| `modrinth.com`, `curseforge.com` | Mod arama ve indirme |
| `adoptium.net` ve diğer Java sağlayıcıları | Java kurulumu |

Sürüm listeleri hâlâ Polyfrost'un açık veri sunucusundan gelir: PolyPlus'la ilgisi yoktur ama o
sunucu kapanırsa yeni sürüm listesi gelmez. **Ayarlar → Bağlantılar → Özel sürüm listesi adresi**
ile kendi kopyana yönlendirebilirsin.

## Lisans

Kaynağı [Polyfrost/OneLauncher](https://github.com/Polyfrost/OneLauncher) v2.16.1, telif hakkı
© 2023 ve sonrası Polyfrost ve katkıda bulunanlar. Aralık 2026'da yukarıda yazılan değişiklikler
yapıldı. Bu depo **GPL-3.0** ile lisanslıdır ([LICENSE](./LICENSE), [ATTRIBUTION.md](./ATTRIBUTION.md)).
Launcher'ı başkalarına verirsen kaynak kodunu da aynı lisansla vermen gerekir.
