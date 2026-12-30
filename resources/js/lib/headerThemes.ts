export interface HeaderThemeStyle {
    key: string;
    name: string;
    subtitle: string;
    defaultGreeting: string;
    topbarBg: string;
    headerBg: string;
    headerBorder: string;
    accentRibbonBg: string;
    accentRibbonText: string;
    accentDot: string;
    swatchColors: [string, string, string];
    ornamentType:
        | 'none'
        | 'idul_fitri'
        | 'ramadhan'
        | 'kemerdekaan'
        | 'hut_pringsewu'
        | 'natal'
        | 'tahun_baru'
        | 'imlek';
}

export const HEADER_THEMES: Record<string, HeaderThemeStyle> = {
    default: {
        key: 'default',
        name: 'Standar Resmi BAPPERIDA',
        subtitle: 'Desain normal harian — Deep Forest Emerald & Pearl White',
        defaultGreeting: '',
        topbarBg: '#024425',
        headerBg: 'bg-white/95',
        headerBorder: 'border-slate-200/80',
        accentRibbonBg: 'bg-[#024425]',
        accentRibbonText: 'text-emerald-100',
        accentDot: '#34D399',
        swatchColors: ['#024425', '#006c3a', '#FFFFFF'],
        ornamentType: 'none',
    },
    idul_fitri: {
        key: 'idul_fitri',
        name: 'Hari Raya Idul Fitri',
        subtitle: 'Nuansa Emerald & Emas dengan ornamen Ketupat & Bulan Sabit halus',
        defaultGreeting: 'Selamat Hari Raya Idul Fitri — Mohon Maaf Lahir & Batin',
        topbarBg: '#064E3B',
        headerBg: 'bg-gradient-to-r from-[#ECFDF5]/95 via-white/95 to-[#FEFCE8]/95',
        headerBorder: 'border-amber-300/70',
        accentRibbonBg: 'bg-gradient-to-r from-[#064E3B] via-[#047857] to-[#92400E]',
        accentRibbonText: 'text-amber-100',
        accentDot: '#FBBF24',
        swatchColors: ['#064E3B', '#D97706', '#FEF9C3'],
        ornamentType: 'idul_fitri',
    },
    ramadhan: {
        key: 'ramadhan',
        name: 'Bulan Suci Ramadhan',
        subtitle: 'Nuansa Malam Zamrud & Lentera Fanoos Emas yang hangat',
        defaultGreeting: 'Marhaban Ya Ramadhan — Selamat Menunaikan Ibadah Puasa',
        topbarBg: '#022C22',
        headerBg: 'bg-gradient-to-r from-[#F0FDF4]/95 via-white/95 to-[#FFFBEB]/95',
        headerBorder: 'border-emerald-300/70',
        accentRibbonBg: 'bg-gradient-to-r from-[#022C22] via-[#065F46] to-[#022C22]',
        accentRibbonText: 'text-amber-200',
        accentDot: '#FCD34D',
        swatchColors: ['#022C22', '#065F46', '#FCD34D'],
        ornamentType: 'ramadhan',
    },
    kemerdekaan: {
        key: 'kemerdekaan',
        name: 'HUT Kemerdekaan RI (17 Agustus)',
        subtitle: 'Aksen Merah Putih Nasional yang tegas, berwibawa & elegan',
        defaultGreeting: 'Dirgahayu Republik Indonesia — Bersatu, Berdaulat, Indonesia Maju',
        topbarBg: '#991B1B',
        headerBg: 'bg-gradient-to-r from-[#FEF2F2]/95 via-white/95 to-[#FEF2F2]/95',
        headerBorder: 'border-red-300/80',
        accentRibbonBg: 'bg-gradient-to-r from-[#991B1B] via-[#DC2626] to-[#991B1B]',
        accentRibbonText: 'text-white',
        accentDot: '#FEF08A',
        swatchColors: ['#991B1B', '#DC2626', '#FFFFFF'],
        ornamentType: 'kemerdekaan',
    },
    hut_pringsewu: {
        key: 'hut_pringsewu',
        name: 'HUT Kabupaten Pringsewu (3 April)',
        subtitle: 'Ornamen Tapis Lampung & Emas Pringsewu khas Jejama Secancanan',
        defaultGreeting: 'Dirgahayu Kabupaten Pringsewu — Jejama Secancanan Maju & Berkelanjutan',
        topbarBg: '#024425',
        headerBg: 'bg-gradient-to-r from-[#ECFDF5]/95 via-[#FFFBEB]/90 to-[#ECFDF5]/95',
        headerBorder: 'border-amber-400/70',
        accentRibbonBg: 'bg-gradient-to-r from-[#024425] via-[#B45309] to-[#024425]',
        accentRibbonText: 'text-amber-100',
        accentDot: '#FDE68A',
        swatchColors: ['#024425', '#B45309', '#FDE68A'],
        ornamentType: 'hut_pringsewu',
    },
    natal: {
        key: 'natal',
        name: 'Hari Raya Natal',
        subtitle: 'Pine Green, Crimson & Kepingan Salju geometris yang lembut',
        defaultGreeting: 'Selamat Hari Raya Natal — Semoga Damai & Kasih Menyertai Kita Semua',
        topbarBg: '#14532D',
        headerBg: 'bg-gradient-to-r from-[#F0FDF4]/95 via-white/95 to-[#FEF2F2]/95',
        headerBorder: 'border-red-200/80',
        accentRibbonBg: 'bg-gradient-to-r from-[#14532D] via-[#991B1B] to-[#14532D]',
        accentRibbonText: 'text-amber-100',
        accentDot: '#FDE047',
        swatchColors: ['#14532D', '#991B1B', '#F8FAFC'],
        ornamentType: 'natal',
    },
    tahun_baru: {
        key: 'tahun_baru',
        name: 'Tahun Baru Masehi',
        subtitle: 'Midnight Navy & Champagne Gold dengan percikan bintang elegan',
        defaultGreeting: 'Selamat Tahun Baru — Semangat Baru Membangun Kabupaten Pringsewu',
        topbarBg: '#0F172A',
        headerBg: 'bg-gradient-to-r from-[#F8FAFC]/95 via-white/95 to-[#FFFBEB]/95',
        headerBorder: 'border-amber-300/80',
        accentRibbonBg: 'bg-gradient-to-r from-[#0F172A] via-[#1E3A8A] to-[#B45309]',
        accentRibbonText: 'text-amber-100',
        accentDot: '#FBBF24',
        swatchColors: ['#0F172A', '#1E3A8A', '#F59E0B'],
        ornamentType: 'tahun_baru',
    },
    imlek: {
        key: 'imlek',
        name: 'Tahun Baru Imlek',
        subtitle: 'Crimson Vermilion & Emas dengan ornamen Lampion tradisional halus',
        defaultGreeting: 'Selamat Tahun Baru Imlek — Gong Xi Fa Cai, Semoga Sejahtera & Harmonis',
        topbarBg: '#7F1D1D',
        headerBg: 'bg-gradient-to-r from-[#FEF2F2]/95 via-[#FFFBEB]/95 to-[#FEF2F2]/95',
        headerBorder: 'border-amber-400/80',
        accentRibbonBg: 'bg-gradient-to-r from-[#7F1D1D] via-[#B91C1C] to-[#92400E]',
        accentRibbonText: 'text-amber-200',
        accentDot: '#FCD34D',
        swatchColors: ['#7F1D1D', '#B91C1C', '#FBBF24'],
        ornamentType: 'imlek',
    },
};

export const HEADER_THEME_LIST: HeaderThemeStyle[] = Object.values(HEADER_THEMES);

export const getHeaderThemeStyle = (key?: string | null): HeaderThemeStyle => {
    if (key && HEADER_THEMES[key]) {
        return HEADER_THEMES[key];
    }
    return HEADER_THEMES.default;
};
