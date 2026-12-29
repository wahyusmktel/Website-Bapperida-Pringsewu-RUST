<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, Link, useForm } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { notify } from '@/lib/toast';
import {
    Home,
    ChevronRight,
    MessageSquareHeart,
    BarChart3,
    ClipboardEdit,
    MessageSquare,
    CheckCircle2,
    Send,
    Loader2,
    Award,
    Users,
    Sparkles,
} from 'lucide-vue-next';

interface IkmElement {
    code: string;
    label: string;
    nrr: number;
    score: number;
}

interface IkmSummary {
    total_respondents: number;
    ikm_score: number;
    grade: string;
    grade_label: string;
    elements: IkmElement[];
    by_service: { service: string; count: number }[];
    by_gender: { L: number; P: number };
}

interface FeedbackItem {
    id: string;
    respondent_name: string;
    occupation: string;
    service_type: string;
    ikm_score: number;
    feedback: string;
    survey_year: number;
    created_at: string;
}

interface Props {
    summary: IkmSummary;
    recentFeedback: FeedbackItem[];
}

const props = defineProps<Props>();

type SectionTab = 'dashboard' | 'survei' | 'ulasan';
const activeTab = ref<SectionTab>('dashboard');
const submittedDone = ref(false);

// SVG Donut Ring
const ringR = 60;
const ringC = 2 * Math.PI * ringR;
const ringOffset = computed(() =>
    ringC * (1 - Math.min(100, Math.max(0, props.summary.ikm_score)) / 100)
);

const highestElement = computed(() => {
    const list = props.summary.elements ?? [];
    if (list.length === 0) return null;
    return [...list].sort((a, b) => b.score - a.score)[0];
});

// --- 9 UNSUR PELAYANAN PERMENPAN-RB NO. 14 TAHUN 2017 ---
const questions: {
    key:
        | 'u1_persyaratan'
        | 'u2_prosedur'
        | 'u3_waktu'
        | 'u4_biaya'
        | 'u5_produk'
        | 'u6_kompetensi'
        | 'u7_perilaku'
        | 'u8_pengaduan'
        | 'u9_sarana';
    code: string;
    title: string;
    question: string;
}[] = [
    {
        key: 'u1_persyaratan',
        code: 'U1',
        title: 'Persyaratan Pelayanan',
        question: 'Bagaimana pendapat Saudara tentang kesesuaian persyaratan pelayanan dengan jenis pelayanannya?',
    },
    {
        key: 'u2_prosedur',
        code: 'U2',
        title: 'Sistem, Mekanisme & Prosedur',
        question: 'Bagaimana pemahaman Saudara tentang kemudahan prosedur pelayanan di BAPPERIDA Pringsewu?',
    },
    {
        key: 'u3_waktu',
        code: 'U3',
        title: 'Waktu Penyelesaian',
        question: 'Bagaimana pendapat Saudara tentang kecepatan waktu dalam memberikan pelayanan?',
    },
    {
        key: 'u4_biaya',
        code: 'U4',
        title: 'Biaya / Tarif Pelayanan',
        question: 'Bagaimana pendapat Saudara tentang kewajaran biaya/tarif pelayanan (seluruh layanan gratis/Rp0)?',
    },
    {
        key: 'u5_produk',
        code: 'U5',
        title: 'Produk Spesifikasi Jenis Pelayanan',
        question: 'Bagaimana pendapat Saudara tentang kesesuaian produk pelayanan antara yang tercantum dengan hasil yang diberikan?',
    },
    {
        key: 'u6_kompetensi',
        code: 'U6',
        title: 'Kompetensi Pelaksana',
        question: 'Bagaimana pendapat Saudara tentang kompetensi/kemampuan petugas dalam pelayanan?',
    },
    {
        key: 'u7_perilaku',
        code: 'U7',
        title: 'Perilaku Pelaksana',
        question: 'Bagaimana pendapat Saudara tentang perilaku petugas dalam pelayanan terkait kesopanan dan keramahan?',
    },
    {
        key: 'u8_pengaduan',
        code: 'U8',
        title: 'Penanganan Pengaduan, Saran & Masukan',
        question: 'Bagaimana pendapat Saudara tentang kualitas penanganan pengaduan, saran, dan masukan pengguna layanan?',
    },
    {
        key: 'u9_sarana',
        code: 'U9',
        title: 'Sarana dan Prasarana',
        question: 'Bagaimana pendapat Saudara tentang kualitas sarana dan prasarana pelayanan (fisik maupun portal digital)?',
    },
];

const scoreChoices = [
    { val: 1, label: 'Tidak Sesuai' },
    { val: 2, label: 'Kurang Sesuai' },
    { val: 3, label: 'Sesuai' },
    { val: 4, label: 'Sangat Sesuai' },
];

const form = useForm({
    respondent_name: '',
    gender: 'L',
    age_group: '31-40',
    education: 'S1',
    occupation: 'Masyarakat Umum',
    service_type: 'Permohonan Data & Informasi',
    u1_persyaratan: 4,
    u2_prosedur: 4,
    u3_waktu: 4,
    u4_biaya: 4,
    u5_produk: 4,
    u6_kompetensi: 4,
    u7_perilaku: 4,
    u8_pengaduan: 4,
    u9_sarana: 4,
    feedback: '',
    website_hp: '',
});

const livePreviewScore = computed(() => {
    const sum =
        form.u1_persyaratan +
        form.u2_prosedur +
        form.u3_waktu +
        form.u4_biaya +
        form.u5_produk +
        form.u6_kompetensi +
        form.u7_perilaku +
        form.u8_pengaduan +
        form.u9_sarana;
    return ((sum / 9) * 25).toFixed(1);
});

const submitSurvey = () => {
    if (form.processing) return;
    form.post('/ikm', {
        preserveScroll: true,
        onSuccess: () => {
            submittedDone.value = true;
            notify.success(
                'Terima Kasih atas Penilaian Anda!',
                'Survei Kepuasan Masyarakat berhasil tersimpan dan langsung memperbarui nilai IKM.'
            );
            form.reset();
            form.gender = 'L';
            form.age_group = '31-40';
            form.education = 'S1';
            form.occupation = 'Masyarakat Umum';
            form.service_type = 'Permohonan Data & Informasi';
            activeTab.value = 'dashboard';
            window.scrollTo({ top: 0, behavior: 'smooth' });
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Mengirim Survei', Object.values(errors)[0] || 'Periksa kembali isian survei Anda.');
        },
    });
};

const gradeScale = [
    { grade: 'A', label: 'Sangat Baik', range: '88,31 – 100,00', color: 'bg-emerald-50 text-[#024425] border-emerald-200' },
    { grade: 'B', label: 'Baik', range: '76,61 – 88,30', color: 'bg-sky-50 text-sky-900 border-sky-200' },
    { grade: 'C', label: 'Kurang Baik', range: '65,00 – 76,60', color: 'bg-amber-50 text-amber-900 border-amber-200' },
    { grade: 'D', label: 'Tidak Baik', range: '25,00 – 64,99', color: 'bg-rose-50 text-rose-800 border-rose-200' },
];
</script>

<template>
    <Head>
        <title>Indeks Kepuasan Masyarakat (IKM / SKM) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Survei Kepuasan Masyarakat (SKM) dan Indeks Kepuasan Masyarakat (IKM) BAPPERIDA Kabupaten Pringsewu berbasis 9 Unsur Pelayanan PermenPAN-RB Nomor 14 Tahun 2017."
        />
        <meta property="og:title" content="Indeks Kepuasan Masyarakat (IKM) - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pantau nilai IKM real-time 9 unsur pelayanan publik dan berikan penilaian Anda untuk peningkatan kualitas layanan BAPPERIDA Pringsewu."
        />
    </Head>

    <PublicLayout title="Indeks Kepuasan Masyarakat (IKM)">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Indeks Kepuasan Masyarakat (IKM)</span>
                </nav>
            </div>
        </div>

        <!-- Hero Header -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-9 sm:py-12">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2.5 max-w-2xl">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="inline-flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                            <MessageSquareHeart class="w-3.5 h-3.5" />
                            <span>Survei Kepuasan Masyarakat (SKM)</span>
                        </span>
                        <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-bold text-[#024425]">
                            PermenPAN-RB No. 14 Tahun 2017
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Indeks Kepuasan Masyarakat (IKM) BAPPERIDA Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Transparansi pengukuran kualitas pelayanan publik berbasis 9 unsur standar nasional. Partisipasi Anda membantu kami menghadirkan pelayanan perencanaan, riset, dan informasi yang lebih cepat, ramah, dan akuntabel.
                    </p>
                </div>

                <div class="shrink-0">
                    <button
                        type="button"
                        class="nav-gloss inline-flex items-center gap-2 px-5 py-3 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs sm:text-sm font-bold shadow-sm cursor-pointer transition-colors"
                        @click="activeTab = 'survei'"
                    >
                        <ClipboardEdit class="w-4 h-4" />
                        <span>Isi Survei Kepuasan Sekarang</span>
                    </button>
                </div>
            </div>
        </section>

        <!-- Main Content -->
        <section class="max-w-7xl mx-auto px-4 sm:px-8 py-8 sm:py-10 space-y-6">
            <!-- Success Banner -->
            <div
                v-if="submittedDone"
                class="rounded-md bg-emerald-50 border border-emerald-200 p-4 flex items-start gap-3"
            >
                <CheckCircle2 class="w-5 h-5 text-[#006c3a] shrink-0 mt-0.5" />
                <div class="text-xs text-[#024425]">
                    <p class="font-extrabold">Terima kasih! Penilaian Anda telah terekam secara real-time.</p>
                    <p class="text-slate-600 mt-0.5">Nilai IKM dan grafik 9 unsur di bawah telah otomatis diperbarui.</p>
                </div>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200 overflow-x-auto">
                <button
                    type="button"
                    :class="[
                        activeTab === 'dashboard'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'dashboard'"
                >
                    <BarChart3 class="w-4 h-4" />
                    <span>Dashboard Hasil IKM</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'survei'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'survei'"
                >
                    <ClipboardEdit class="w-4 h-4" />
                    <span>Isi Survei Kepuasan (9 Unsur)</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'ulasan'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'ulasan'"
                >
                    <MessageSquare class="w-4 h-4" />
                    <span>Saran &amp; Masukan Warga ({{ recentFeedback.length }})</span>
                </button>
            </div>

            <!-- TAB 1: DASHBOARD HASIL IKM -->
            <div v-if="activeTab === 'dashboard'" class="space-y-6">
                <!-- 4 KPI Cards -->
                <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#024425]">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Nilai IKM Real-Time</span>
                        <span class="block text-2xl font-extrabold text-[#024425] tabular-nums mt-1">
                            {{ summary.ikm_score }} <span class="text-xs font-semibold text-slate-400">/ 100</span>
                        </span>
                    </div>
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#006c3a]">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Mutu Pelayanan</span>
                        <span class="block text-xl font-extrabold text-[#006c3a] mt-1">
                            {{ summary.grade }} — {{ summary.grade_label }}
                        </span>
                    </div>
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-[#0369a1]">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Total Responden</span>
                        <span class="block text-2xl font-extrabold text-slate-900 tabular-nums mt-1">
                            {{ summary.total_respondents }} <span class="text-xs font-semibold text-slate-400">Orang</span>
                        </span>
                    </div>
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 border-t-3 border-t-amber-600">
                        <span class="block text-[10px] font-extrabold uppercase text-slate-400">Unsur Tertinggi</span>
                        <span class="block text-xs font-extrabold text-slate-900 mt-1 line-clamp-2">
                            {{ highestElement ? `${highestElement.code} • ${highestElement.label} (${highestElement.score})` : '—' }}
                        </span>
                    </div>
                </div>

                <!-- Gauge + 9 Unsur Chart -->
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                    <!-- Left: Donut Gauge & Grade Scale -->
                    <div class="lg:col-span-4 space-y-4">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-6 text-center flex flex-col items-center">
                            <span class="text-[11px] font-extrabold uppercase tracking-wider text-slate-400">
                                Indeks Kepuasan Masyarakat
                            </span>
                            <div class="relative w-40 h-40 my-4 flex items-center justify-center">
                                <svg class="w-40 h-40 -rotate-90" viewBox="0 0 150 150" aria-hidden="true">
                                    <circle cx="75" cy="75" :r="ringR" fill="none" stroke="#e2e8f0" stroke-width="14" />
                                    <circle
                                        cx="75"
                                        cy="75"
                                        :r="ringR"
                                        fill="none"
                                        stroke="#006c3a"
                                        stroke-width="14"
                                        stroke-linecap="round"
                                        :stroke-dasharray="ringC"
                                        :stroke-dashoffset="ringOffset"
                                        class="transition-all duration-700"
                                    />
                                </svg>
                                <div class="absolute inset-0 flex flex-col items-center justify-center">
                                    <span class="text-3xl font-extrabold text-[#024425] tabular-nums">{{ summary.ikm_score }}</span>
                                    <span class="px-2 py-0.5 mt-1 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-extrabold text-[#024425]">
                                        Mutu {{ summary.grade }} ({{ summary.grade_label }})
                                    </span>
                                </div>
                            </div>
                            <div class="w-full grid grid-cols-2 gap-2 pt-3 border-t border-slate-100 text-xs">
                                <div class="bg-slate-50 rounded-sm p-2">
                                    <span class="block text-[10px] text-slate-400 font-bold">Laki-laki</span>
                                    <strong class="text-slate-800 tabular-nums">{{ summary.by_gender.L }} org</strong>
                                </div>
                                <div class="bg-slate-50 rounded-sm p-2">
                                    <span class="block text-[10px] text-slate-400 font-bold">Perempuan</span>
                                    <strong class="text-slate-800 tabular-nums">{{ summary.by_gender.P }} org</strong>
                                </div>
                            </div>
                        </div>

                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 space-y-2.5">
                            <div class="flex items-center gap-1.5 text-xs font-extrabold text-[#024425]">
                                <Award class="w-4 h-4 text-[#006c3a]" />
                                <span>Kategori Mutu PermenPAN-RB 14/2017</span>
                            </div>
                            <div class="space-y-1.5">
                                <div
                                    v-for="g in gradeScale"
                                    :key="g.grade"
                                    class="flex items-center justify-between px-3 py-1.5 rounded-xs border text-[11px] font-bold"
                                    :class="g.color"
                                >
                                    <span>Mutu {{ g.grade }} — {{ g.label }}</span>
                                    <span class="tabular-nums">{{ g.range }}</span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Right: 9 Unsur Pelayanan Breakdown -->
                    <div class="lg:col-span-8 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                        <div class="pb-2 border-b border-slate-100">
                            <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                Capaian 9 Unsur Pelayanan Publik (U1 – U9)
                            </h3>
                            <p class="text-xs text-slate-500">
                                Nilai Rata-Rata (NRR skala 1–4) dan Nilai Konversi (skala 25–100) dari seluruh responden terverifikasi.
                            </p>
                        </div>

                        <div class="space-y-3.5">
                            <div v-for="el in summary.elements" :key="el.code" class="space-y-1">
                                <div class="flex items-center justify-between gap-2 text-xs">
                                    <span class="font-bold text-slate-800">
                                        <span class="inline-block w-7 text-[#006c3a] font-extrabold">{{ el.code }}</span>
                                        {{ el.label }}
                                    </span>
                                    <span class="font-extrabold text-[#024425] tabular-nums shrink-0">
                                        {{ el.score }}
                                        <span class="text-[10px] font-semibold text-slate-400">(NRR {{ el.nrr }})</span>
                                    </span>
                                </div>
                                <div class="h-2.5 w-full rounded-xs bg-slate-100 overflow-hidden">
                                    <div
                                        class="h-full rounded-xs bg-gradient-to-r from-[#024425] to-[#006c3a] transition-all duration-500"
                                        :style="{ width: `${el.score}%` }"
                                    />
                                </div>
                            </div>
                        </div>

                        <div v-if="summary.by_service.length > 0" class="pt-4 border-t border-slate-100 space-y-2">
                            <span class="text-[11px] font-extrabold uppercase tracking-wider text-slate-400 flex items-center gap-1.5">
                                <Users class="w-3.5 h-3.5 text-[#006c3a]" /> Distribusi Responden per Jenis Layanan
                            </span>
                            <div class="flex flex-wrap gap-2">
                                <span
                                    v-for="sv in summary.by_service"
                                    :key="sv.service"
                                    class="px-2.5 py-1 rounded-xs bg-slate-50 border border-slate-200 text-[11px] font-bold text-slate-700"
                                >
                                    {{ sv.service }}: <strong class="text-[#024425]">{{ sv.count }}</strong>
                                </span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- TAB 2: FORMULIR SURVEI KEPUASAN (SKM 9 UNSUR) -->
            <div v-else-if="activeTab === 'survei'" class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-6">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 pb-4 border-b border-slate-100">
                    <div>
                        <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                            Kuesioner Resmi PermenPAN-RB No. 14/2017
                        </span>
                        <h3 class="text-base sm:text-lg font-extrabold text-[#024425]">
                            Formulir Survei Kepuasan Masyarakat BAPPERIDA Pringsewu
                        </h3>
                    </div>
                    <div class="px-3.5 py-2 rounded-sm bg-emerald-50 border border-emerald-200 text-right shrink-0">
                        <span class="block text-[10px] font-bold uppercase text-slate-500">Pratinjau Skor Anda</span>
                        <span class="text-base font-extrabold text-[#024425] tabular-nums">{{ livePreviewScore }} / 100</span>
                    </div>
                </div>

                <form @submit.prevent="submitSurvey" class="space-y-6">
                    <!-- Honeypot -->
                    <input v-model="form.website_hp" type="text" name="website_hp" tabindex="-1" autocomplete="off" class="hidden" aria-hidden="true" />

                    <!-- Bagian 1: Profil Responden -->
                    <div class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama / Inisial (Opsional)</label>
                            <input v-model="form.respondent_name" type="text" placeholder="Contoh: Budi S. (boleh dikosongkan)" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Kelamin *</label>
                            <select v-model="form.gender" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="L">Laki-laki</option>
                                <option value="P">Perempuan</option>
                            </select>
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kelompok Usia *</label>
                            <select v-model="form.age_group" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="<20">&lt; 20 Tahun</option>
                                <option value="20-30">20 – 30 Tahun</option>
                                <option value="31-40">31 – 40 Tahun</option>
                                <option value="41-50">41 – 50 Tahun</option>
                                <option value=">50">&gt; 50 Tahun</option>
                            </select>
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Pendidikan Terakhir *</label>
                            <select v-model="form.education" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="SD/SMP">SD / SMP</option>
                                <option value="SMA/SMK">SMA / SMK / Sederajat</option>
                                <option value="D3">Diploma (D1/D2/D3)</option>
                                <option value="S1">Sarjana (S1 / D4)</option>
                                <option value="S2/S3">Pascasarjana (S2 / S3)</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Pekerjaan Utama *</label>
                            <select v-model="form.occupation" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="Masyarakat Umum">Masyarakat Umum</option>
                                <option value="PNS/ASN">PNS / ASN / PPPK</option>
                                <option value="Pegawai Swasta">Pegawai Swasta</option>
                                <option value="Wiraswasta/UMKM">Wiraswasta / Pelaku UMKM</option>
                                <option value="Pelajar/Mahasiswa">Pelajar / Mahasiswa / Akademisi</option>
                                <option value="TNI/Polri">TNI / Polri</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Layanan yang Diterima *</label>
                            <select v-model="form.service_type" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="Permohonan Data & Informasi">Permohonan Data &amp; Informasi</option>
                                <option value="Konsultasi Perencanaan (RKPD/RPJMD)">Konsultasi Perencanaan (RKPD/RPJMD)</option>
                                <option value="Layanan Riset & Inovasi (RIDA)">Layanan Riset &amp; Inovasi (RIDA)</option>
                                <option value="Layanan Pengaduan / Aspirasi">Layanan Pengaduan / Aspirasi</option>
                                <option value="Kunjungan / Koordinasi OPD">Kunjungan / Koordinasi OPD</option>
                            </select>
                        </div>
                    </div>

                    <!-- Bagian 2: 9 Unsur Pelayanan -->
                    <div class="space-y-3.5 pt-2 border-t border-slate-100">
                        <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Penilaian 9 Unsur Pelayanan (Pilih 1–4 pada setiap unsur)
                        </h4>

                        <div
                            v-for="q in questions"
                            :key="q.key"
                            class="rounded-md border border-slate-200/90 bg-slate-50/50 p-4 space-y-3"
                        >
                            <div>
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-extrabold mr-1.5">
                                    {{ q.code }}
                                </span>
                                <span class="text-xs font-extrabold text-slate-900">{{ q.title }}</span>
                                <p class="text-xs text-slate-600 mt-1">{{ q.question }}</p>
                            </div>
                            <div class="grid grid-cols-2 sm:grid-cols-4 gap-2">
                                <button
                                    v-for="ch in scoreChoices"
                                    :key="ch.val"
                                    type="button"
                                    :class="[
                                        form[q.key] === ch.val
                                            ? 'bg-[#024425] text-white border-[#024425] shadow-xs'
                                            : 'bg-white text-slate-700 border-slate-200 hover:border-[#006c3a] hover:bg-emerald-50/40',
                                        'px-3 py-2.5 rounded-sm border text-xs font-bold transition-colors cursor-pointer text-center min-h-[44px]',
                                    ]"
                                    @click="form[q.key] = ch.val"
                                >
                                    {{ ch.val }} — {{ ch.label }}
                                </button>
                            </div>
                        </div>
                    </div>

                    <!-- Bagian 3: Saran & Masukan -->
                    <div class="space-y-1.5">
                        <label class="block text-xs font-bold text-slate-700">
                            Saran &amp; Masukan Perbaikan Pelayanan (Opsional)
                        </label>
                        <textarea
                            v-model="form.feedback"
                            rows="3"
                            placeholder="Sampaikan saran konstruktif Anda untuk peningkatan kualitas layanan BAPPERIDA Kabupaten Pringsewu..."
                            class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>

                    <div class="flex justify-end">
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss inline-flex items-center gap-2 px-6 py-3 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs sm:text-sm font-bold cursor-pointer disabled:opacity-60"
                        >
                            <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                            <Send v-else class="w-4 h-4" />
                            <span>Kirim Penilaian Survei IKM</span>
                        </button>
                    </div>
                </form>
            </div>

            <!-- TAB 3: ULASAN & SARAN MASYARAKAT -->
            <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <article
                    v-for="fb in recentFeedback"
                    :key="fb.id"
                    class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 space-y-2.5"
                >
                    <div class="flex items-center justify-between gap-2">
                        <div>
                            <h4 class="text-xs font-extrabold text-slate-900">{{ fb.respondent_name }}</h4>
                            <span class="text-[10px] text-slate-500 font-semibold">
                                {{ fb.occupation }} • {{ fb.service_type }}
                            </span>
                        </div>
                        <span class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] text-[10px] font-extrabold tabular-nums">
                            <Sparkles class="w-3 h-3 text-[#006c3a]" /> {{ fb.ikm_score }}
                        </span>
                    </div>
                    <p class="text-xs text-slate-700 leading-relaxed italic">“{{ fb.feedback }}”</p>
                </article>
            </div>
        </section>
    </PublicLayout>
</template>
