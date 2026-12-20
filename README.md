# abutment-rs

Solver ringan berbasis Rust (tanpa dependensi eksternal) untuk analisis stabilitas awal abutment tipe gravitasi sederhana per meter lebar.

## Fitur (v0.1)
- Tekanan tanah aktif Rankine (tanah non-kohesif, c = 0, urugan datar)
- Perhitungan berat sendiri fondasi, dinding, dan tanah di atas tumit
- Cek angka keamanan guling (SF >= 2.0) dan geser (SF >= 1.5)
- Cek eksentrisitas (|e| <= B/6) dan tegangan dasar tanah (maksimum/minimum)

## Struktur Proyek
- `src/soil.rs` — parameter tanah & koefisien Rankine
- `src/geometry.rs` — dimensi abutment
- `src/stability.rs` — perhitungan gaya, momen, SF, dan tegangan dasar
- `src/main.rs` — kasus uji dan tampilan laporan

## Cara Menjalankan
```bash
cargo test
cargo run