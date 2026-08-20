# Tahsis İsim-Değiştirme Duyarlılığı Denetimi

**Tarih:** 2026-08-21
**Kapsam:** Issue #190 / AUD-006B, R-ALLOC sırası ve sonlu-sermaye gözlemi
**Ekonomik otorite:** `NO_ECONOMIC_CLAIM`

## 1. Denetim sorusu

Expert davranışı ve kanonik lineage sabit kalırken yalnız dispatch hash'i için
Expert adlarının değiştirilmesi, mevcut deterministik exposure-slot sırasının
terminal equity veya slot yakalamasını değiştirmesine neden oluyor mu?

`LOCKED_INVARIANT`: bu, ilan edilmiş tabanın duyarlılık ölçümüdür; daha iyi sıra
araması veya ranker kanıtı değildir.

## 2. Repo bulguları

`PROJECT_EVIDENCE_SUPPORTED`: R-ALLOC; `RUNTIME_SCHEDULER_SPEC` §5,
`CANDIDATE_LIFECYCLE_SPEC` §6 ve D-103 tarafından artan
`sha1(Canon(expert_id))` olarak tanımlanır. `runloop.rs` bu kuralı uygular.

`PROJECT_EVIDENCE_SUPPORTED`: D-120 öncesinde `usdm_sim.rs`, Expert registry
tablo sırasını kullanıyordu. Bu nedenle issue'nun full finite-capital
simülasyonun zaten R-ALLOC kullandığı öncülü yanlıştı. Compute `scheduler.rs`
task parçalamayı yönetir; tahsis politikası değildir.

## 3. Literatür sınırı

`LITERATURE_SUPPORTED`: Rodriguez Dominguez ve Noguer i Alonso, paralel strateji
uygulamalarının bağımsız olmadığı ve ortak pozisyonun karşılaştırmaları
karıştırabildiği capacity deney tasarımlarını inceler [1]. Bu, deney birimlerinin
açık olmasını ve duyarlılık koşullarının açıklanmasını destekler.

`DESIGN_INFERENCE`: makale V8'in semantic-alias üretecini, dispatch hash'ini,
contention key'ini, churn metriğini, simulator seam'ini veya ekonomik otoritesini
tanımlamaz. Bunlar proje sözleşmeleridir ve yerel test gerektirir.

## 4. D-120 kararı

`PROVISIONAL_DECISION`: varsayılan USD-M simülatörü candidate yoluyla aynı
kanonik R-ALLOC sırasını kullanır. Yalnız-audit gözlem seam'i sadece dispatch
hash alias'ını değiştirebilir; evaluator lookup, kanonik Expert ID, candidate
kimliği ve cashflow lineage değişmez.

Audit, tekrarlı baseline determinizm kontrolü ve 100 sürümlü deterministik
semantic-alias trial çalıştırır. Terminal-equity dağılımı, baseline delta
sınırları, dispatch-order kimlikleri ve karşılaştırılabilir global allocation
epoch'larındaki admitted-set churn'ü raporlanır. Başarısız trial veya emitted
population drift final yayını engeller.

## 5. Yorum sınırı

`PROJECT_EVIDENCE_SUPPORTED`: `scheduler_rename_sensitivity.json`,
`portfolio_conditional: true` ve `NO_ECONOMIC_CLAIM` taşıyan mühendislik audit
makbuzudur. Sıfır veya sıfır-dışı varyans kârlılık, optimal tahsis, execution
geçerliliği veya promotion hazırlığını kanıtlamaz. Bu audit canlı sermayeyi veya
frozen OOS verisini yetkilendirmez.

## Kaynak

1. A. Rodriguez Dominguez ve M. Noguer i Alonso, “Robustness or Crowding:
   Experimental Design for Trading Strategy Capacity,” arXiv:2608.08405, 2026.
   https://arxiv.org/abs/2608.08405
