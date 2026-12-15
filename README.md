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

## Optional: Skip password on wake

By default Windows shows the lock screen when the display wakes up, and
some background jobs (browser automation, anything needing an unlocked desktop)
can stall while the session is locked. If that affects you:

1. Right-click the tray icon.
2. Click **Skip password on wake (admin)**.
3. Click **Yes** on the Windows prompt. Done.

What it does, and nothing more:

- While Eyelid is **ON**, "Require a password on wakeup" is set to *No*.
- When you turn Eyelid **OFF**, or exit, your **original** setting is restored.
- It registers one scheduled task named `Eyelid` so it starts with admin rights at login without asking again.
- To undo everything, click the same menu item again (it removes the task and restores the setting).

**Security note:** while Eyelid is ON with this option, anyone who opens your laptop
gets straight into your session. Use it only on a device you physically control.
It is off by default.

If a Startup shortcut exists, it keeps working: it hands over to the admin task automatically.

## Download

Get `eyelid.exe` from the [Releases](../../releases) page. No installer.

### Windows says "Windows protected your PC"?

This is expected. The exe is not code-signed (certificates cost money), so
SmartScreen warns about any new unsigned program. To run it:

1. Click **More info**
2. Click **Run anyway**

**Is it safe?** You don't have to take my word for it:

- It is open source, one file: [`src/main.rs`](src/main.rs).
- It makes **no network connections**.
- Basic mode needs **no admin rights**, writes **no files** and changes **no settings**.
- The optional "Skip password on wake" is the only thing that changes anything: one power setting and one scheduled task, both undone when you untick it. While it is active, a tiny `restore.txt` in `%LOCALAPPDATA%\Eyelid` remembers your original value.
- Releases are built by GitHub Actions from this repository, and a SHA-256 is published next to each exe.
  Check it in PowerShell: `Get-FileHash eyelid.exe -Algorithm SHA256`
- Or build it yourself (below).

## Build from source

```
cargo build --release
```

Output: `target/release/eyelid.exe`. Requires Rust (stable) and the MSVC toolchain.

## Troubleshooting

- **Screen never turns off:** a tool simulating keyboard/mouse input (pyautogui, AutoHotkey clicks, mouse jigglers) counts as input. Playwright, Selenium and Puppeteer normally don't.
- **Eyelid doesn't start after moving the exe:** the scheduled task points to the old path. Run `schtasks /delete /tn Eyelid /f` in an admin Command Prompt, then start Eyelid again.
- **PC goes to sleep:** Eyelid does not prevent sleep. Set Sleep/Hibernate to "Never" and, on laptops, "When I close the lid" to "Do nothing".
- Some laptops with Modern Standby handle monitor-off differently.

## Roadmap

- Start-with-Windows option in the tray menu (without admin)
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

## Opsional: Lewati password saat layar menyala

Secara default Windows menampilkan lock screen saat layar menyala, dan beberapa
pekerjaan latar belakang (automation browser, apa pun yang butuh desktop terbuka)
bisa tersendat selama sesi terkunci. Kalau itu masalah Anda:

1. Klik kanan ikon tray.
2. Klik **Skip password on wake (admin)**.
3. Klik **Yes** pada prompt Windows. Selesai.

Yang dilakukannya, tidak lebih:

- Selama Eyelid **ON**, "Require a password on wakeup" diset ke *No*.
- Saat Eyelid dimatikan (**OFF**) atau ditutup, setting **asli** Anda dikembalikan.
- Mendaftarkan satu scheduled task bernama `Eyelid` supaya jalan dengan hak admin saat login tanpa bertanya lagi.
- Untuk membatalkan semuanya, klik menu yang sama sekali lagi (task dihapus dan setting dipulihkan).

**Catatan keamanan:** selama Eyelid ON dengan opsi ini, siapa pun yang membuka laptop Anda
langsung masuk ke sesi Anda. Pakai hanya di perangkat yang Anda kuasai secara fisik.
Opsi ini mati secara default.

Kalau shortcut Startup sudah ada, tetap bekerja: ia menyerahkan ke task admin secara otomatis.

## Unduh

Ambil `eyelid.exe` dari halaman [Releases](../../releases). Tanpa installer.

### Muncul "Windows protected your PC"?

Ini wajar. File exe belum ditandatangani (sertifikat berbayar), jadi SmartScreen
memperingatkan setiap program baru yang tidak bertanda tangan. Cara menjalankan:

1. Klik **More info**
2. Klik **Run anyway**

**Aman?** Tidak perlu percaya begitu saja:

- Open source, satu file: [`src/main.rs`](src/main.rs).
- **Tidak ada koneksi jaringan**.
- Mode dasar **tidak butuh admin**, **tidak menulis file**, dan **tidak mengubah setting**.
- Hanya opsi "Skip password on wake" yang mengubah sesuatu: satu setting daya dan satu scheduled task, keduanya dibatalkan saat opsinya dicentang ulang. Saat aktif, file kecil `restore.txt` di `%LOCALAPPDATA%\Eyelid` menyimpan nilai asli Anda.
- Rilis dibuat oleh GitHub Actions dari repo ini, dan SHA-256 dipublikasikan di samping exe.
  Cek di PowerShell: `Get-FileHash eyelid.exe -Algorithm SHA256`
- Atau build sendiri (di bawah).

## Build dari source

```
cargo build --release
```

Hasil: `target/release/eyelid.exe`. Butuh Rust (stable) dan toolchain MSVC.

## Pemecahan masalah

- **Layar tidak pernah mati:** tool yang menyimulasikan input keyboard/mouse (pyautogui, klik AutoHotkey, mouse jiggler) dihitung sebagai input. Playwright, Selenium, dan Puppeteer biasanya tidak.
- **Eyelid tidak jalan setelah exe dipindah:** scheduled task menunjuk ke lokasi lama. Jalankan `schtasks /delete /tn Eyelid /f` di Command Prompt admin, lalu jalankan Eyelid lagi.
- **PC tidur:** Eyelid tidak mencegah sleep. Set Sleep/Hibernate ke "Never" dan, di laptop, "When I close the lid" ke "Do nothing".
- Beberapa laptop dengan Modern Standby menangani monitor-off secara berbeda.

## Lisensi

MIT
