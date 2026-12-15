# Eyelid

**Turn your screen off when you're idle. Everything else keeps running.**

A tiny Windows tray tool. No input for 5 minutes → the display turns off.
Touch the mouse, touchpad or keyboard → it wakes up. Processes, services,
downloads, browsers and network connections are not affected.

*Bahasa Indonesia: [scroll down](#bahasa-indonesia).*

## Why

- Run a laptop as a home server, download box, render machine or bot host without a glowing panel 24/7.
- Save power and heat from the backlight.
- Reduce wear on the panel and burn-in risk on OLED screens.
- Any "leave it running" job where you only occasionally look at the screen.

## How it works

1. Eyelid is **ON** when it starts.
2. No keyboard / mouse / touchpad input for the timeout (default **5 min**) → display off.
3. Any input → display wakes, the idle timer restarts.
4. Turn it **OFF** and Eyelid does nothing; Windows behaves as usual.

It only switches the monitor power state (the same call Windows uses itself).
It does not sleep, lock or hibernate your PC.

## Usage

| Action | How |
|---|---|
| Toggle ON/OFF | `Ctrl+Alt+L` or left-click the tray icon |
| Menu / Exit | Right-click the tray icon |
| Status | Green dot = ON, grey dot = OFF (hover for details) |
| Custom timeout | `eyelid.exe --timeout 120` (seconds, 5 to 86400) |
| Start with Windows | `Win+R` → `shell:startup` → put a shortcut to `eyelid.exe` there |

## Download

Get `eyelid.exe` from the [Releases](../../releases) page. No installer, no admin rights.

### Windows says "Windows protected your PC"?

This is expected. The exe is not code-signed (certificates cost money), so
SmartScreen warns about any new unsigned program. To run it:

1. Click **More info**
2. Click **Run anyway**

**Is it safe?** You don't have to take my word for it:

- It is open source, a single file of roughly 250 lines: [`src/main.rs`](src/main.rs).
- It makes **no network connections**, needs **no admin rights**, writes **no files** and touches **no registry**.
- Releases are built by GitHub Actions from this repository, and a SHA-256 is published next to each exe.
  Check it in PowerShell: `Get-FileHash eyelid.exe -Algorithm SHA256`
- Or build it yourself (below).

## Build from source

```
cargo build --release
```

Output: `target/release/eyelid.exe`. Requires Rust (stable) and the MSVC toolchain.

## Limitations

- Tools that **simulate keyboard/mouse input** (pyautogui, AutoHotkey clicks, mouse jigglers) count as input and keep the screen on. Playwright, Selenium and Puppeteer normally don't.
- Eyelid does not prevent sleep. For a machine you leave running, also set Sleep/Hibernate to "Never" and, on laptops, "When I close the lid" to "Do nothing".
- Some laptops with Modern Standby handle monitor-off differently.
- Lock screen: if Windows locks the session, waking the screen shows the lock screen.

## Roadmap

- Start-with-Windows option in the tray menu
- Optional notification on toggle
- Configurable hotkey
- Measured RAM/CPU numbers in this README

## License

MIT

---

<a name="bahasa-indonesia"></a>

# Eyelid (Bahasa Indonesia)

**Matikan layar saat tidak dipakai. Semua yang lain tetap berjalan.**

Tool tray Windows yang sangat kecil. Tidak ada input selama 5 menit → layar mati.
Gerakkan mouse, touchpad, atau tekan keyboard → layar menyala lagi. Proses,
service, download, browser, dan koneksi jaringan tidak terpengaruh.

## Kenapa

- Menjalankan laptop sebagai server rumahan, mesin download/render, atau bot tanpa layar menyala 24/7.
- Hemat listrik dan mengurangi panas dari backlight.
- Mengurangi keausan panel dan risiko burn-in pada layar OLED.
- Pekerjaan apa pun yang cukup ditinggal dan hanya sesekali dicek.

## Cara kerja

1. Eyelid **ON** saat pertama dijalankan.
2. Tidak ada input keyboard/mouse/touchpad selama batas waktu (default **5 menit**) → layar mati.
3. Ada input → layar menyala, timer idle mulai dari nol.
4. Kalau dimatikan (**OFF**), Eyelid tidak melakukan apa pun dan Windows berperilaku normal.

Eyelid hanya mengubah status daya monitor (panggilan yang sama dengan yang dipakai Windows sendiri).
Tidak membuat PC tidur, terkunci, atau hibernate.

## Pemakaian

| Aksi | Cara |
|---|---|
| ON/OFF | `Ctrl+Alt+L` atau klik kiri ikon tray |
| Menu / Keluar | Klik kanan ikon tray |
| Status | Titik hijau = ON, abu-abu = OFF (arahkan kursor untuk detail) |
| Ubah timeout | `eyelid.exe --timeout 120` (detik, 5 sampai 86400) |
| Jalan saat Windows start | `Win+R` → `shell:startup` → taruh shortcut `eyelid.exe` di sana |

## Unduh

Ambil `eyelid.exe` dari halaman [Releases](../../releases). Tanpa installer, tanpa hak admin.

### Muncul "Windows protected your PC"?

Ini wajar. File exe belum ditandatangani (sertifikat berbayar), jadi SmartScreen
memperingatkan setiap program baru yang tidak bertanda tangan. Cara menjalankan:

1. Klik **More info**
2. Klik **Run anyway**

**Aman?** Tidak perlu percaya begitu saja:

- Open source, satu file sekitar 250 baris: [`src/main.rs`](src/main.rs).
- **Tidak ada koneksi jaringan**, **tidak butuh admin**, **tidak menulis file**, dan **tidak menyentuh registry**.
- Rilis dibuat oleh GitHub Actions dari repo ini, dan SHA-256 dipublikasikan di samping exe.
  Cek di PowerShell: `Get-FileHash eyelid.exe -Algorithm SHA256`
- Atau build sendiri (di bawah).

## Build dari source

```
cargo build --release
```

Hasil: `target/release/eyelid.exe`. Butuh Rust (stable) dan toolchain MSVC.

## Keterbatasan

- Tool yang **menyimulasikan input keyboard/mouse** (pyautogui, klik AutoHotkey, mouse jiggler) dihitung sebagai input dan membuat layar tetap menyala. Playwright, Selenium, dan Puppeteer biasanya tidak.
- Eyelid tidak mencegah sleep. Untuk mesin yang ditinggal, set juga Sleep/Hibernate ke "Never" dan, di laptop, "When I close the lid" ke "Do nothing".
- Beberapa laptop dengan Modern Standby menangani monitor-off secara berbeda.
- Lock screen: kalau Windows mengunci sesi, layar yang menyala akan menampilkan lock screen.

## Lisensi

MIT
