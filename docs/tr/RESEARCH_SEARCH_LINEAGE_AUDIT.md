# Araştırma Arama-Soy Hattı ve Multiplicity Denetimi

**Tarih:** 2026-08-21
**Kapsam:** Issue #187 / AUD-004B
**Ekonomik otorite:** `NO_ECONOMIC_CLAIM`

## 1. Kanıt sınırı

`LOCKED_INVARIANT`: mühendislik tamlığı istatistiksel doğrulama değildir. Bir
ledger, bildirilen denemelerin saklandığını kanıtlayabilir; geçerli PBO veya DSR
için gereken hizalı getiri matrisi, CSCV bölümleri, seçim kuralı, covariance ve
moment girdilerini uyduramaz.

## 2. Depo bulguları

`PROJECT_EVIDENCE_SUPPORTED`: mevcut `GlobalTrialLedger` araştırma seçimi,
parametre, lineage ve replay attempt bilgisi taşıyordu; D-119 öncesinde terminal
durum, performans özeti, deterministik kalıcılık ve preregistered variant-hash
kümesine karşı completeness seal yoktu.

`PROJECT_EVIDENCE_SUPPORTED`: `evaluation/multiple_testing.rs` Rust modül
ağacına bağlı değildi ve gerçek çağırıcısı yoktu. Hardcoded aile/performans
değerleri yazıyor; `(pruned + falsified) / total` ifadesini PBO,
`1 / (1 + ln(total))` ifadesini DSR diye etiketliyordu. Bunlar yetkili PBO/DSR
hesapları değildir. D-119 bu yüzeyi production'a bağlamak yerine kaldırır.

## 3. Literatür doğrulaması

`LITERATURE_SUPPORTED`: Koshiyama ve Firoozye, backtest overfitting'i parametre
seçimi sorunu olarak ele alır ve parametre/gözlem sayısına bağlı covariance-
penalty düzeltmeleri önerir [1]. Bu, tam arama bağlamının tutulmasını destekler;
silinen hardcoded formülleri doğrulamaz.

`LITERATURE_SUPPORTED`: Deep, Deep ve Lamptey; katı information-set disiplini
ve bağımsız test dönemleri içeren yorumlanabilir walk-forward çerçeve sunar [2].
Bu, hipotez traceability ve dürüst OOS doğrulamasını destekler; V8'in trial-
conservation şemasını veya eksik girdilerle sayısal PBO/DSR'yi yetkilendirmez.

## 4. D-119 kararı

`PROVISIONAL_DECISION`: `GlobalTrialLedger` tek araştırma-seçimi otoritesi olarak
kalır. Her üretilen varyant değişmez hedef-metrik lineage'ıyla değerlendirmeden
önce kaydedilir ve evaluator hatası dahil tek tipli terminal duruma ulaşır.
Eksik, fazla, yinelenen veya nonterminal
trial debt fail-closed olur.

`PROJECT_EVIDENCE_SUPPORTED`: deterministik `research_family_ledger.jsonl` ve
`multiple_testing.json` uygulama makbuzlarıdır, ekonomik kanıt değildir. PBO ve
DSR, tam input sözleşmeleri var olana dek `null / UNCOMPUTED` kalır. Makbuzlar
`NO_ECONOMIC_CLAIM` taşır.

## 5. İddia edilmeyenler

Bu denetim kârlılık, canlı işlem, promoted hipotez, doğrulanmış execution veya
sayısal PBO/DSR sonucu desteklemez. Frozen OOS açılmadı.

## Kaynaklar

1. A. Koshiyama ve N. Firoozye, arXiv:1905.05023, 2019.
   https://arxiv.org/abs/1905.05023
2. G. Deep, A. Deep ve W. Lamptey, arXiv:2512.12924, 2025.
   https://arxiv.org/abs/2512.12924
