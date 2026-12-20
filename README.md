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
| Menu | Right-click the tray icon |
| Keep system awake | Menu item, checked by default: no sleep from inactivity while Eyelid is ON |
| Remove Eyelid | Menu → **Uninstall Eyelid...** (see below) |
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

## Keep system awake

While Eyelid is ON, it tells Windows the system is in use, so the PC does not go
to sleep just because you are away. This is what keeps music, downloads and
automation running with the screen off. It is checked by default; untick it in the
menu if you want normal sleep behaviour. Closing the lid or pressing the power
button still puts the PC to sleep (change that in Windows Power Options).

## Uninstall

Right-click the tray icon → **Uninstall Eyelid...** → Yes. It:

- restores your original "password on wake" setting,
- removes the `Eyelid` scheduled task and any Eyelid shortcut in the Startup folders,
- deletes its small data folder and `eyelid.exe` itself.

If the exe was started with admin rights you will see one Windows prompt first.
Manual removal, if the menu is not reachable: run `schtasks /delete /tn Eyelid /f`
in an admin Command Prompt, delete the shortcut in `shell:startup`, then delete `eyelid.exe`.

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
- Basic mode needs **no admin rights**, writes **no files** and changes **no settings** (apart from telling Windows not to sleep while ON, which ends when Eyelid exits).
- The optional "Skip password on wake" is the only thing that changes anything else: one power setting and one scheduled task, both undone when you untick it or uninstall. While it is active, a tiny `restore.txt` in `%LOCALAPPDATA%\Eyelid` remembers your original value.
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
- **Music or jobs pause when the screen turns off:** keep "Keep system awake" checked, set Sleep to "Never" in Windows Power Options and, on laptops, "When I close the lid" to "Do nothing". Run `powercfg /a` to see which sleep states your PC supports.
- Some laptops with Modern Standby handle monitor-off differently and may still throttle background apps.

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
| Menu | Klik kanan ikon tray |
| Jaga sistem tetap bangun | Item menu, tercentang secara default: tidak tidur karena tidak ada aktivitas saat Eyelid ON |
| Hapus Eyelid | Menu → **Uninstall Eyelid...** (lihat di bawah) |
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

## Jaga sistem tetap bangun

Saat Eyelid ON, Eyelid memberi tahu Windows bahwa sistem sedang dipakai, jadi PC tidak
tidur hanya karena Anda menjauh. Inilah yang menjaga musik, download, dan automation tetap
jalan saat layar mati. Opsi ini tercentang secara default; hilangkan centangnya di menu
kalau ingin perilaku sleep normal. Menutup lid atau menekan tombol power tetap membuat PC
tidur (ubah di Power Options Windows).

## Hapus (uninstall)

Klik kanan ikon tray → **Uninstall Eyelid...** → Yes. Yang dilakukan:

- mengembalikan setting "password saat bangun" yang asli,
- menghapus scheduled task `Eyelid` dan shortcut Eyelid di folder Startup,
- menghapus folder datanya yang kecil dan `eyelid.exe` itu sendiri.

Kalau exe dijalankan dengan hak admin, akan muncul satu prompt Windows dulu.
Hapus manual kalau menu tidak bisa dijangkau: jalankan `schtasks /delete /tn Eyelid /f`
di Command Prompt admin, hapus shortcut di `shell:startup`, lalu hapus `eyelid.exe`.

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
- Mode dasar **tidak butuh admin**, **tidak menulis file**, dan **tidak mengubah setting** (selain memberi tahu Windows agar tidak tidur saat ON, yang berakhir saat Eyelid ditutup).
- Hanya opsi "Skip password on wake" yang mengubah hal lain: satu setting daya dan satu scheduled task, keduanya dibatalkan saat opsinya dicentang ulang atau saat uninstall. Saat aktif, file kecil `restore.txt` di `%LOCALAPPDATA%\Eyelid` menyimpan nilai asli Anda.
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
- **Musik atau pekerjaan terjeda saat layar mati:** biarkan "Keep system awake" tercentang, set Sleep ke "Never" di Power Options Windows dan, di laptop, "When I close the lid" ke "Do nothing". Jalankan `powercfg /a` untuk melihat status sleep yang didukung PC Anda.
- Beberapa laptop dengan Modern Standby menangani monitor-off secara berbeda dan masih bisa membatasi aplikasi latar belakang.

## Lisensi

MIT
