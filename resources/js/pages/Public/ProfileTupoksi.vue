<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import {
    Home,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    Layers,
} from 'lucide-vue-next';

interface FunctionItem {
    number: string;
    text: string;
}

interface UnitDutyItem {
    code: string;
    unit: string;
    head: string;
    duties: string[];
}

interface TupoksiData {
    id: string;
    hero_title: string;
    hero_subtitle: string;
    main_duty: string;
    legal_basis: string;
    official_functions: FunctionItem[];
    unit_duties: UnitDutyItem[];
}

interface Props {
    tupoksi: TupoksiData;
}

defineProps<Props>();

const currentSlide = ref(0);

const slides = [
    {
        id: 'tugas',
        tag: 'MANDAT UTAMA',
        title: 'TUGAS BAPPERIDA',
        subtitle: 'Bupati & Pemerintah Kabupaten Pringsewu',
    },
    {
        id: 'fungsi',
        tag: 'EMPAT PILAR FUNGSI',
        title: '4 FUNGSI UTAMA',
        subtitle: 'Penyelenggaraan Urusan Penunjang Pemerintahan',
    },
    {
        id: 'sekretariat',
        tag: 'KOORDINASI ADMINISTRASI',
        title: 'TUPOKSI SEKRETARIAT',
        subtitle: 'Pembinaan Administrasi, Umum & Keuangan',
    },
    {
        id: 'bidang-teknis',
        tag: '5 BIDANG OPERASIONAL',
        title: 'TUPOKSI 5 BIDANG',
        subtitle: 'PPE, IPW, PPM, PSDA & RIDA',
    },
];

const totalSlides = slides.length;

const nextSlide = () => {
    currentSlide.value = (currentSlide.value + 1) % totalSlides;
};

const prevSlide = () => {
    currentSlide.value = (currentSlide.value - 1 + totalSlides) % totalSlides;
};

const goToSlide = (idx: number) => {
    currentSlide.value = idx;
};

const handleKeyDown = (e: KeyboardEvent) => {
    if (e.key === 'ArrowDown') {
        nextSlide();
    } else if (e.key === 'ArrowUp') {
        prevSlide();
    }
};

onMounted(() => {
    window.addEventListener('keydown', handleKeyDown);
});

onUnmounted(() => {
    window.removeEventListener('keydown', handleKeyDown);
});
</script>

<template>
    <Head>
        <title>Tugas Pokok &amp; Fungsi (TUPOKSI) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta name="description" :content="tupoksi.hero_subtitle" />
    </Head>

    <PublicLayout title="Tugas Pokok & Fungsi">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="text-slate-400">Profil</span>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Tugas Pokok &amp; Fungsi</span>
                </nav>
            </div>
        </div>

        <!-- Editorial Header Banner (Soft Light Putih + Motif Tapis Lampung) -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-14">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-3">
                <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                    Mandat Resmi Kedinasan
                </span>
                <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] max-w-4xl leading-tight">
                    {{ tupoksi.hero_title }}
                </h1>
                <p class="text-sm sm:text-base text-slate-600 max-w-3xl leading-relaxed">
                    {{ tupoksi.hero_subtitle }}
                </p>
            </div>
        </section>

        <!-- Main Content -->
        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-14">
                <!-- SECTION 1: INTERACTIVE VERTICAL SLIDER SHOWCASE -->
                <section class="space-y-5">
                    <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4">
                        <div class="space-y-1">
                            <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em] block">
                                Eksplorasi Interaktif
                            </span>
                            <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                                Ringkasan Tugas &amp; Fungsi BAPPERIDA
                            </h2>
                            <p class="text-xs sm:text-sm text-slate-600">
                                Gunakan tombol navigasi atas / bawah atau klik indikator untuk menelusuri pilar tupoksi.
                            </p>
                        </div>

                        <!-- Slider Counter & Controller Buttons -->
                        <div class="flex items-center gap-3">
                            <div class="text-xs font-mono font-bold text-slate-600 bg-white px-3 py-1.5 rounded-md border border-slate-200 shadow-2xs">
                                <span class="text-[#024425] text-sm">0{{ currentSlide + 1 }}</span>
                                <span class="text-slate-400 mx-1">/</span>
                                <span>0{{ totalSlides }}</span>
                            </div>
                            <div class="flex items-center gap-1.5">
                                <button
                                    type="button"
                                    class="w-9 h-9 rounded-md bg-white hover:bg-emerald-50 border border-slate-200 hover:border-[#006c3a] text-slate-700 hover:text-[#024425] flex items-center justify-center transition-all shadow-2xs cursor-pointer"
                                    title="Slide Sebelumnya (Atas)"
                                    @click="prevSlide"
                                >
                                    <ChevronUp class="w-5 h-5" />
                                </button>
                                <button
                                    type="button"
                                    class="w-9 h-9 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white flex items-center justify-center transition-all shadow-xs cursor-pointer"
                                    title="Slide Berikutnya (Bawah)"
                                    @click="nextSlide"
                                >
                                    <ChevronDown class="w-5 h-5" />
                                </button>
                            </div>
                        </div>
                    </div>

                    <!-- Main Interactive Vertical Slider Box -->
                    <div class="relative rounded-lg bg-white border border-slate-200/90 shadow-xs overflow-hidden min-h-[460px] flex flex-col lg:flex-row">
                        <!-- Side Left: Stepper & Brand -->
                        <div class="lg:w-5/12 bg-[#024425] text-white p-7 sm:p-9 flex flex-col justify-between relative overflow-hidden">
                            <img
                                src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                                alt=""
                                class="absolute inset-0 w-full h-full object-cover opacity-15 pointer-events-none"
                                aria-hidden="true"
                            />
                            <div class="absolute inset-0 bg-gradient-to-br from-[#024425]/95 via-[#024425]/88 to-[#006c3a]/75 pointer-events-none" />

                            <div class="relative z-10 space-y-2.5">
                                <span class="block text-[11px] font-extrabold tracking-[0.18em] uppercase text-emerald-300">
                                    {{ slides[currentSlide].tag }}
                                </span>
                                <h3 class="text-xl sm:text-2xl font-extrabold text-white leading-tight">
                                    {{ slides[currentSlide].title }}
                                </h3>
                                <p class="text-xs sm:text-sm text-emerald-100/85">
                                    {{ slides[currentSlide].subtitle }}
                                </p>
                            </div>

                            <!-- Stepper -->
                            <div class="relative z-10 my-6 py-4 border-y border-white/15 space-y-2">
                                <button
                                    v-for="(s, idx) in slides"
                                    :key="s.id"
                                    type="button"
                                    class="w-full text-left flex items-center gap-3 p-2.5 rounded-sm cursor-pointer transition-all"
                                    :class="currentSlide === idx ? 'bg-white/15 text-white' : 'text-emerald-100/65 hover:text-white hover:bg-white/5'"
                                    @click="goToSlide(idx)"
                                >
                                    <span
                                        class="w-7 h-7 rounded-xs flex items-center justify-center font-mono text-xs font-extrabold transition-colors shrink-0"
                                        :class="currentSlide === idx ? 'bg-amber-400 text-slate-950' : 'bg-white/10 text-emerald-200'"
                                    >
                                        0{{ idx + 1 }}
                                    </span>
                                    <span class="text-xs font-bold leading-tight">
                                        {{ s.title }}
                                    </span>
                                </button>
                            </div>

                            <div class="relative z-10 text-[11px] text-emerald-200/75 flex items-center justify-between">
                                <span>Pemerintah Kab. Pringsewu</span>
                                <span class="font-mono font-bold">BAPPERIDA</span>
                            </div>
                        </div>

                        <!-- Side Right: Dynamic Slide Content -->
                        <div class="lg:w-7/12 p-7 sm:p-10 flex flex-col justify-center bg-slate-50/40">
                            <!-- SLIDE 1: TUGAS POKOK BAPPERIDA -->
                            <div v-if="currentSlide === 0" class="space-y-6 tupoksi-fade">
                                <span class="text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a] block">
                                    Amanat Tugas Pokok
                                </span>

                                <blockquote class="text-lg sm:text-2xl font-extrabold text-[#024425] leading-snug">
                                    "{{ tupoksi.main_duty }}"
                                </blockquote>

                                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 pt-2">
                                    <div class="p-4 rounded-md bg-white border border-slate-200 shadow-2xs space-y-1 border-t-2 border-t-[#024425]">
                                        <div class="text-[10px] font-extrabold text-[#006c3a] uppercase">Pilar 01</div>
                                        <div class="text-xs font-extrabold text-slate-900">Perencanaan Pembangunan</div>
                                        <p class="text-[11px] text-slate-500">Penyusunan haluan jangka panjang, menengah, dan tahunan.</p>
                                    </div>
                                    <div class="p-4 rounded-md bg-white border border-slate-200 shadow-2xs space-y-1 border-t-2 border-t-[#024425]">
                                        <div class="text-[10px] font-extrabold text-[#006c3a] uppercase">Pilar 02</div>
                                        <div class="text-xs font-extrabold text-slate-900">Riset Daerah</div>
                                        <p class="text-[11px] text-slate-500">Pengkajian ilmiah dan evidence-based policymaking.</p>
                                    </div>
                                    <div class="p-4 rounded-md bg-white border border-slate-200 shadow-2xs space-y-1 border-t-2 border-t-[#024425]">
                                        <div class="text-[10px] font-extrabold text-[#006c3a] uppercase">Pilar 03</div>
                                        <div class="text-xs font-extrabold text-slate-900">Inovasi Daerah</div>
                                        <p class="text-[11px] text-slate-500">Penguatan ekosistem daya cipta dan efisiensi publik.</p>
                                    </div>
                                </div>
                            </div>

                            <!-- SLIDE 2: 4 FUNGSI UTAMA -->
                            <div v-else-if="currentSlide === 1" class="space-y-5 tupoksi-fade">
                                <div>
                                    <span class="text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a] block">
                                        {{ tupoksi.official_functions.length }} Butir Fungsi Resmi
                                    </span>
                                    <h3 class="text-lg sm:text-xl font-extrabold text-[#024425] mt-1">
                                        Penyelenggaraan Fungsi BAPPERIDA
                                    </h3>
                                </div>

                                <div class="space-y-3">
                                    <div
                                        v-for="(fn, idx) in tupoksi.official_functions"
                                        :key="idx"
                                        class="p-4 rounded-md bg-white border border-slate-200/90 shadow-2xs flex items-start gap-3.5 hover:border-[#006c3a] transition-colors"
                                    >
                                        <span class="w-8 h-8 rounded-sm bg-[#024425] text-white font-extrabold text-xs flex items-center justify-center shrink-0 mt-0.5 tabular-nums">
                                            {{ fn.number }}
                                        </span>
                                        <p class="text-xs sm:text-sm text-slate-700 font-medium leading-relaxed">
                                            {{ fn.text }}
                                        </p>
                                    </div>
                                </div>
                            </div>

                            <!-- SLIDE 3: TUPOKSI SEKRETARIAT -->
                            <div v-else-if="currentSlide === 2" class="space-y-5 tupoksi-fade">
                                <div class="space-y-1.5">
                                    <span class="text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a] block">
                                        Sekretariat Badan
                                    </span>
                                    <h3 class="text-lg sm:text-xl font-extrabold text-[#024425] leading-tight">
                                        Pengoordinasian &amp; Pelayanan Administrasi
                                    </h3>
                                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                        Sekretariat bertugas memberikan pelayanan administratif, pengoordinasian program kerja, dan pengelolaan sumber daya bagi seluruh unit kerja di lingkungan BAPPERIDA.
                                    </p>
                                </div>

                                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
                                    <div class="p-4 rounded-md bg-white border border-slate-200 shadow-2xs space-y-1">
                                        <span class="text-[10px] font-extrabold text-[#006c3a] uppercase">Subbag Umpeg</span>
                                        <div class="text-xs font-extrabold text-slate-900">Umum &amp; Kepegawaian</div>
                                        <p class="text-[11px] text-slate-500">Tata usaha kedinasan, arsip, protokol, dan pembinaan ASN.</p>
                                    </div>
                                    <div class="p-4 rounded-md bg-white border border-slate-200 shadow-2xs space-y-1">
                                        <span class="text-[10px] font-extrabold text-[#006c3a] uppercase">Fungsional</span>
                                        <div class="text-xs font-extrabold text-slate-900">Perencanaan &amp; Keuangan</div>
                                        <p class="text-[11px] text-slate-500">Penyusunan anggaran DPA, pelaporan SAKIP, dan pertanggungjawaban APBD.</p>
                                    </div>
                                </div>
                            </div>

                            <!-- SLIDE 4: TUPOKSI 5 BIDANG TEKNIS -->
                            <div v-else class="space-y-5 tupoksi-fade">
                                <div class="space-y-1.5">
                                    <span class="text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a] block">
                                        Unit Pelaksana Teknis
                                    </span>
                                    <h3 class="text-lg sm:text-xl font-extrabold text-[#024425] leading-tight">
                                        5 Bidang Teknis Pembangunan BAPPERIDA
                                    </h3>
                                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                        Meliputi Bidang PPE (Perencanaan &amp; Evaluasi), IPW (Infrastruktur &amp; Wilayah), PPM (Pemerintahan &amp; SDM), PSDA (Ekonomi &amp; SDA), serta RIDA (Riset &amp; Inovasi).
                                    </p>
                                </div>

                                <div class="grid grid-cols-2 sm:grid-cols-3 gap-2.5 pt-1 text-center">
                                    <div class="p-3 rounded-md bg-white border border-slate-200 shadow-2xs">
                                        <div class="text-xs font-extrabold text-[#024425]">BIDANG PPE</div>
                                        <div class="text-[10px] text-slate-500 mt-0.5">RPJMD / RKPD &amp; Evaluasi</div>
                                    </div>
                                    <div class="p-3 rounded-md bg-white border border-slate-200 shadow-2xs">
                                        <div class="text-xs font-extrabold text-[#024425]">BIDANG IPW</div>
                                        <div class="text-[10px] text-slate-500 mt-0.5">Tata Ruang &amp; Infrastruktur</div>
                                    </div>
                                    <div class="p-3 rounded-md bg-white border border-slate-200 shadow-2xs">
                                        <div class="text-xs font-extrabold text-[#024425]">BIDANG PPM</div>
                                        <div class="text-[10px] text-slate-500 mt-0.5">Kesehatan, Pendidikan &amp; Sosial</div>
                                    </div>
                                    <div class="p-3 rounded-md bg-white border border-slate-200 shadow-2xs">
                                        <div class="text-xs font-extrabold text-[#024425]">BIDANG PSDA</div>
                                        <div class="text-[10px] text-slate-500 mt-0.5">Pertanian Agribisnis &amp; UMKM</div>
                                    </div>
                                    <div class="p-3 rounded-md bg-white border border-slate-200 shadow-2xs col-span-2 sm:col-span-1">
                                        <div class="text-xs font-extrabold text-[#024425]">BIDANG RIDA</div>
                                        <div class="text-[10px] text-slate-500 mt-0.5">Riset Ilmiah &amp; Inovasi IID</div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- SECTION 2: RINCIAN LENGKAP TUGAS OPERASIONAL PER UNIT KERJA -->
                <section v-if="tupoksi.unit_duties.length > 0" class="space-y-7 pt-8 border-t border-slate-200">
                    <div class="text-center max-w-2xl mx-auto space-y-1.5">
                        <span class="text-xs font-extrabold text-[#006c3a] uppercase tracking-[0.16em]">
                            Penjabaran Lengkap
                        </span>
                        <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight">
                            Rincian Tugas Sekretariat &amp; 5 Bidang Kerja
                        </h2>
                        <p class="text-xs sm:text-sm text-slate-600">
                            {{ tupoksi.legal_basis }}
                        </p>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
                        <div
                            v-for="(u, idx) in tupoksi.unit_duties"
                            :key="idx"
                            class="p-6 rounded-md bg-white border border-slate-200/90 shadow-2xs hover:border-[#006c3a] hover:shadow-sm transition-all flex flex-col justify-between space-y-4 border-t-2 border-t-[#024425]"
                        >
                            <div class="space-y-3">
                                <div class="flex items-center justify-between">
                                    <span class="text-[11px] font-extrabold px-2.5 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] uppercase tracking-wider">
                                        {{ u.code }}
                                    </span>
                                    <div class="w-8 h-8 rounded-sm bg-slate-50 border border-slate-100 text-[#006c3a] flex items-center justify-center">
                                        <Layers class="w-4 h-4" />
                                    </div>
                                </div>
                                <h3 class="text-sm font-extrabold text-slate-900 leading-snug">
                                    {{ u.unit }}
                                </h3>
                                <p class="text-xs text-slate-600 leading-relaxed italic">
                                    {{ u.head }}
                                </p>
                            </div>

                            <div class="pt-4 border-t border-slate-100 space-y-2">
                                <span class="text-[11px] font-extrabold text-[#024425] uppercase tracking-wider block">
                                    Uraian Fungsi Operasional
                                </span>
                                <ul class="space-y-2 text-xs text-slate-600">
                                    <li v-for="(d, dIdx) in u.duties" :key="dIdx" class="flex items-start gap-2">
                                        <span class="w-1.5 h-1.5 rounded-full bg-[#006c3a] mt-1.5 shrink-0" />
                                        <span>{{ d }}</span>
                                    </li>
                                </ul>
                            </div>
                        </div>
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>

<style scoped>
@keyframes tupoksiFade {
    from {
        opacity: 0;
        transform: translateY(10px);
    }
    to {
        opacity: 1;
        transform: translateY(0);
    }
}
.tupoksi-fade {
    animation: tupoksiFade 0.3s ease-out forwards;
}
</style>
