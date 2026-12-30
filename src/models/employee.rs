use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Employee {
    pub id: Uuid,
    #[default]
    pub sort_order: i32,
    pub name: String,
    pub nip: Option<String>,
    pub rank_grade: String,
    pub position: String,
    pub category: String,
    #[default]
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Employee {
    pub async fn seed_defaults_if_empty() -> laravel::Result<()> {
        let count = Self::query()
            .filter(Self::deleted_at.is_null())
            .count()
            .await?;
        if count > 0 {
            return Ok(());
        }

        // 44 Data Pegawai Resmi BAPPERIDA Kabupaten Pringsewu
        let defaults: &[(i32, &str, &str, &str, &str)] = &[
            (1, "Imam Fatkuroji, S.STP., M.IP", "Pembina Tk.I/ IV.b", "Kepala Badan", "Struktural"),
            (2, "Siti Rahma, S.I.Kom", "Pembina/ IV.a", "Sekretaris", "Struktural"),
            (3, "Fitri Faula, S.I.Kom", "Penata Tk.I/ III.d", "Kasubag Umum & Kepegawaian", "Struktural"),
            (4, "Febby Sabel Supriyatna, SE., MM", "Penata Tk.I/ III.d", "Analis Keuangan Pusat & Daerah", "Fungsional"),
            (5, "Evy Suryani Simatupang, MM", "Penata Tk.I/ III.d", "Perencana Ahli Muda", "Fungsional"),
            (6, "Novi Arum Artati, SE", "Penata/ III.c", "Penyusun Kebutuhan Barang Inventaris", "Pelaksana/PPPK"),
            (7, "Nelly Yulianti, A.Md", "Penata Muda Tk.I/ III.b", "Bendahara", "Pelaksana/PPPK"),
            (8, "Muhammad Faisal Zulfikri, SE", "Penata Muda/ III.b", "Analis Perencanaan, Evaluasi & Pelaporan", "Pelaksana/PPPK"),
            (9, "Felik Berimuda Arum", "Pengatur Tk. I/ II.d", "Pengelola Bahan Perencanaan", "Pelaksana/PPPK"),
            (10, "Dicky Rianto, S.Kom", "IX", "Penata Layanan Operasional", "Pelaksana/PPPK"),
            (11, "Ira Feriyalneti, SE", "IX", "Penata Layanan Operasional", "Pelaksana/PPPK"),
            (12, "Bety Astri Jayanti, S.Kom", "IX", "Penata Layanan Operasional", "Pelaksana/PPPK"),
            (13, "Mulyani Lestari", "V", "Pengadministrasi Perkantoran", "Pelaksana/PPPK"),
            (14, "Fani Yudi Setiawan", "V", "Pengadministrasi Perkantoran", "Pelaksana/PPPK"),
            (15, "Nurul Khomsiayun", "V", "Pengadministrasian Perkantoran", "Pelaksana/PPPK"),
            (16, "Asnawati", "I", "Pengelola Umum Operasional", "Pelaksana/PPPK"),
            (17, "Erwin Soni, ST., MM", "Pembina/ IV.a", "Kabid Perekonomian & SDA", "Struktural"),
            (18, "Nurul Khusna H, S.Farm, Apt, M.Kes", "Penata/ III.c", "Perencana Ahli Muda", "Fungsional"),
            (19, "Amrulloh Khusain, M.Kom.I", "Penata/ III.c", "Perencana Ahli Muda", "Fungsional"),
            (20, "Henia Amelia Sasmita, S.P.W.K", "Penata Muda/ III.a", "Perencana Ahli Pertama", "Fungsional"),
            (21, "Arihaniatul Evayanti, SE", "IX", "Perencana Ahli Pertama", "Fungsional"),
            (22, "A. Adam Althusius, ST., MURP", "Pembina/ IV.a", "Kabid Infrastruktur & Pengembangan Wilayah", "Struktural"),
            (23, "Fatkur Rokhman, S.Kom", "Penata/ III.c", "Perencana Ahli Muda", "Fungsional"),
            (24, "Liza Wardani, ST", "Penata Tk.I/ III.d", "Perencana Ahli Muda", "Fungsional"),
            (25, "Erwin Saifulloh, SE", "Penata Muda/ III.a", "Analis Program Pengembangan", "Pelaksana/PPPK"),
            (26, "Nadya Fatrah Balqis, S.P.W.K", "Penata Muda/ III.a", "Perencana Ahli Pertama", "Fungsional"),
            (27, "Fitri Saraswati", "PPPK Paruh Waktu", "PPPK Paruh Waktu", "Pelaksana/PPPK"),
            (28, "Rara Sukma, ST., M.P.W.K", "Pembina/ IV.a", "Kabid Perencanaan Pengendalian & Evaluasi", "Struktural"),
            (29, "Dwi Andysuprianto, S.Si., MM", "Penata/ III.c", "Perencana Ahli Muda", "Fungsional"),
            (30, "Elyani Rafida, SE", "Penata Tk.I/ III.d", "Perencana Ahli Muda", "Fungsional"),
            (31, "Firania Debby Prabhasari, S.IP", "Penata Muda Tk.I/ III.b", "Penalaah Teknis Kebijakan", "Pelaksana/PPPK"),
            (32, "Angelina Laksmiati. R. P, S.P.W.K", "Penata Muda/ III.a", "Perencana Ahli Pertama", "Fungsional"),
            (33, "Surya Tri Saputra, A.Md", "Pengatur Tk.I/ II.d", "Pengelola Data", "Pelaksana/PPPK"),
            (34, "Ismail Nahri Alfajri, M.IP", "Pembina/ IV.a", "Analis Data & Informasi", "Fungsional"),
            (35, "Debit Zuliansyah, ST", "Pembina/ IV.a", "Kabid Pemerintahan & Pembangunan Manusia", "Struktural"),
            (36, "Bambang Adi Pranata, SE., MM", "Penata Tk.I/ III.d", "Perencana Ahli Muda", "Fungsional"),
            (37, "Eka Oktarianti, S.Pt., M.M", "Penata Tk.I/ III.d", "Perencana Ahli Muda", "Fungsional"),
            (38, "Yulia Setyaningrum, S.KM., M.Kes", "Penata Tk.I/ III.d", "Perencana Ahli Muda", "Fungsional"),
            (39, "Muliarta Diputra, S.T", "Penata Muda/ III.a", "Perencana Ahli Pertama", "Fungsional"),
            (40, "M Rizal Sobri, S.Kom", "IX", "Penata Layanan Operasional", "Pelaksana/PPPK"),
            (41, "Fenny Aprilia, S.Sos", "Penata Tk.I/ III.d", "Kabid Riset & Inovasi Daerah", "Struktural"),
            (42, "Eko Waluyo, S.Kom", "Penata/ III.c", "Analis Kebijakan", "Fungsional"),
            (43, "Yasir Arafat, S.K.M., MM", "Penata Tk.I/ III.d", "Analis Kebijakan", "Fungsional"),
            (44, "Eva Desi Yuniarti", "V", "Pengadministrasi Perkantoran", "Pelaksana/PPPK"),
        ];

        for (no, name, rank, pos, cat) in defaults {
            create!(Employee {
                sort_order: *no,
                name: *name,
                rank_grade: *rank,
                position: *pos,
                category: *cat,
                is_active: true,
            })
            .await?;
        }

        Ok(())
    }
}
