<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { Head, Link, useForm, usePage } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { notify } from '@/lib/toast';
import {
    Home,
    ChevronRight,
    FlaskConical,
    Lightbulb,
    Trophy,
    FileText,
    Send,
    Download,
    ExternalLink,
    Search,
    Upload,
    Loader2,
    CheckCircle2,
    BarChart3,
    Building2,
    X,
    ArrowRight,
} from 'lucide-vue-next';

interface ResearchItem {
    id: string;
    item_type: 'hasil_penelitian' | 'layanan_inovasi' | 'hibah_kompetisi' | 'laporan_riset' | string;
    category: string;
    title: string;
    author_or_opd: string;
    year: number;
    status_label: string;
    summary: string;
    image_path: string | null;
    pdf_path: string | null;
    download_count: number;
    sort_order: number;
}

interface Props {
    items: ResearchItem[];
    showInnovationSubmission: boolean;
    submissionsCount: number;
}

const props = defineProps<Props>();
const page = usePage();

type SectionTab = 'ringkasan' | 'penelitian' | 'layanan' | 'kompetisi' | 'laporan' | 'ajukan';
const activeSection = ref<SectionTab>('ringkasan');
const searchQuery = ref('');
const selectedItem = ref<ResearchItem | null>(null);
const focusedItemId = ref<string | null>(null);

const validTabs: SectionTab[] = ['ringkasan', 'penelitian', 'layanan', 'kompetisi', 'laporan', 'ajukan'];

const syncFromQueryParams = () => {
    if (typeof window === 'undefined') return;
    const params = new URLSearchParams(window.location.search);
    const tab = params.get('tab')?.trim() as SectionTab | undefined;
    const itemId = params.get('item')?.trim() || null;

    if (tab && validTabs.includes(tab)) {
        if (tab === 'ajukan' && !props.showInnovationSubmission) {
            activeSection.value = 'ringkasan';
        } else {
            activeSection.value = tab;
        }
    }

    if (itemId) {
        const found = props.items.find((i) => i.id === itemId);
        if (found) {
            focusedItemId.value = found.id;
            // Pastikan tab otomatis sinkron jika hanya ?item=... yang diberikan
            if (!tab) {
                const mapTab: Record<string, SectionTab> = {
                    hasil_penelitian: 'penelitian',
                    layanan_inovasi: 'layanan',
                    hibah_kompetisi: 'kompetisi',
                    laporan_riset: 'laporan',
                };
                activeSection.value = mapTab[found.item_type] || 'ringkasan';
            }
            void nextTick(() => {
                const el = document.getElementById(`rida-item-${found.id}`);
                if (el) {
                    el.scrollIntoView({ behavior: 'smooth', block: 'center' });
                }
            });
        }
    }
};

onMounted(() => {
    syncFromQueryParams();
});

watch(
    () => page.url,
    () => {
        syncFromQueryParams();
    }
);

const sectionMenus = computed(() => {
    const base: { key: SectionTab; label: string; icon: typeof FlaskConical }[] = [
        { key: 'ringkasan', label: 'Ringkasan & Statistik', icon: BarChart3 },
        { key: 'penelitian', label: 'Hasil Penelitian', icon: FlaskConical },
        { key: 'layanan', label: 'Layanan Inovasi', icon: Lightbulb },
        { key: 'kompetisi', label: 'Hibah & Kompetisi', icon: Trophy },
        { key: 'laporan', label: 'Unduh Laporan Riset', icon: FileText },
    ];
    if (props.showInnovationSubmission) {
        base.push({ key: 'ajukan', label: 'Ajukan Riset & Inovasi', icon: Send });
    }
    return base;
});

const penelitianList = computed(() =>
    props.items.filter((i) => i.item_type === 'hasil_penelitian')
);
const layananList = computed(() =>
    props.items.filter((i) => i.item_type === 'layanan_inovasi')
);
const kompetisiList = computed(() =>
    props.items.filter((i) => i.item_type === 'hibah_kompetisi')
);
const laporanList = computed(() =>
    props.items.filter((i) => i.item_type === 'laporan_riset')
);

const filteredPenelitian = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return penelitianList.value;
    return penelitianList.value.filter(
        (i) =>
            i.title.toLowerCase().includes(q) ||
            i.category.toLowerCase().includes(q) ||
            i.author_or_opd.toLowerCase().includes(q)
    );
});

const ridaStats = computed(() => [
    {
        label: 'Penelitian & Kajian Daerah',
        value: `${Math.max(62, penelitianList.value.length * 20)}+`,
        sub: `${penelitianList.value.length} kajian terpublikasi aktif`,
        color: '#024425',
    },
    {
        label: 'Inovasi Terapan & Layanan',
        value: `${Math.max(25, layananList.value.length * 8 + props.submissionsCount)}+`,
        sub: 'Pelaporan IID/IGA & IDSD BRIN',
        color: '#006c3a',
    },
    {
        label: 'Hibah & Kompetisi Inovasi',
        value: `${Math.max(15, kompetisiList.value.length * 7)}+`,
        sub: 'Ajang lomba inovasi kabupaten',
        color: '#b45309',
    },
    {
        label: 'Laporan Riset & Usulan Masuk',
        value: `${laporanList.value.length + props.submissionsCount}`,
        sub: 'Dokumen & proposal terdata',
        color: '#0369a1',
    },
]);

// --- FORM PENGAJUAN RISET & INOVASI MASYARAKAT / KOMPETISI ---
const pdfInputRef = ref<HTMLInputElement | null>(null);
const pdfFileName = ref<string | null>(null);
const submittedSuccess = ref(false);

const subForm = useForm({
    applicant_name: '',
    applicant_type: 'masyarakat',
    institution: '',
    email: '',
    phone: '',
    submission_type: 'kompetisi_inovasi',
    title: '',
    sector: 'Pelayanan Publik',
    summary: '',
    website_hp: '',
    proposal_pdf: null as File | null,
});

const onSelectProposalPdf = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    subForm.proposal_pdf = file;
    pdfFileName.value = file.name;
};

const submitInnovation = () => {
    if (subForm.processing) return;
    subForm.post('/riset-dan-inovasi/ajukan', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            submittedSuccess.value = true;
            notify.success(
                'Pengajuan Berhasil Dikirim!',
                'Usulan riset/inovasi Anda telah tercatat dan akan diverifikasi oleh Bidang RIDA BAPPERIDA.'
            );
            subForm.reset();
            subForm.applicant_type = 'masyarakat';
            subForm.submission_type = 'kompetisi_inovasi';
            subForm.sector = 'Pelayanan Publik';
            pdfFileName.value = null;
            if (pdfInputRef.value) pdfInputRef.value.value = '';
        },
        onError: (errors: Record<string, string>) => {
            notify.error(
                'Pengajuan Belum Berhasil',
                Object.values(errors)[0] || 'Periksa kembali kelengkapan isian dan file proposal PDF Anda.'
            );
        },
    });
};

const openSubmitForm = (type: 'kompetisi_inovasi' | 'inovasi_daerah' | 'usulan_riset') => {
    if (!props.showInnovationSubmission) return;
    subForm.submission_type = type;
    submittedSuccess.value = false;
    activeSection.value = 'ajukan';
    window.scrollTo({ top: 180, behavior: 'smooth' });
};
</script>

<template>
    <Head>
        <title>Riset dan Inovasi Daerah (RIDA) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Portal Riset dan Inovasi Daerah (RIDA) Kabupaten Pringsewu: hasil penelitian PDF, layanan inovasi IID/IGA & IDSD BRIN, hibah & kompetisi inovasi, unduh laporan riset, dan pengajuan inovasi masyarakat."
        />
        <meta property="og:title" content="Riset dan Inovasi Daerah - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Hasil penelitian daerah, layanan inovasi, kompetisi inovasi Pringsewu Innovation Award, dan pengajuan usulan riset masyarakat."
        />
    </Head>

    <PublicLayout title="Riset dan Inovasi Daerah">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">Riset &amp; Inovasi Daerah (RIDA)</span>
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
                            <FlaskConical class="w-3.5 h-3.5" />
                            <span>Bidang Riset dan Inovasi Daerah (RIDA)</span>
                        </span>
                        <span
                            v-if="showInnovationSubmission"
                            class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[10px] font-bold text-[#024425]"
                        >
                            Pengajuan Inovasi &amp; Lomba Dibuka
                        </span>
                    </div>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Riset, Kelitbangan &amp; Inovasi Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Ekosistem penelitian daerah, layanan pembinaan inovasi (IID/IGA Kemendagri &amp; IDSD BRIN), ajang kompetisi inovasi tingkat Kabupaten Pringsewu, serta publikasi laporan riset untuk kemajuan masyarakat.
                    </p>
                </div>

                <div v-if="showInnovationSubmission" class="shrink-0">
                    <button
                        type="button"
                        class="nav-gloss inline-flex items-center gap-2 px-5 py-3 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs sm:text-sm font-bold shadow-sm cursor-pointer transition-colors"
                        @click="openSubmitForm('kompetisi_inovasi')"
                    >
                        <Send class="w-4 h-4" />
                        <span>Ajukan Riset / Daftar Lomba Inovasi</span>
                    </button>
                </div>
            </div>
        </section>

        <!-- Main Layout -->
        <section class="max-w-7xl mx-auto px-4 sm:px-8 py-8 sm:py-10">
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Left Menu Sidebar -->
                <aside class="lg:col-span-3 space-y-4 lg:sticky lg:top-24">
                    <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4">
                        <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] mb-3 pb-2 border-b border-slate-100">
                            Menu Riset &amp; Inovasi
                        </h2>
                        <nav class="flex lg:flex-col gap-1.5 overflow-x-auto pb-1 lg:pb-0">
                            <button
                                v-for="m in sectionMenus"
                                :key="m.key"
                                type="button"
                                :class="[
                                    activeSection === m.key
                                        ? 'bg-[#024425] text-white shadow-xs'
                                        : 'bg-slate-50 text-slate-700 hover:bg-emerald-50 hover:text-[#024425]',
                                    'flex items-center gap-2.5 px-3.5 py-2.5 rounded-sm text-xs font-bold transition-colors whitespace-nowrap shrink-0 cursor-pointer text-left',
                                ]"
                                @click="activeSection = m.key"
                            >
                                <component :is="m.icon" class="w-4 h-4 shrink-0" />
                                <span>{{ m.label }}</span>
                            </button>
                        </nav>
                    </div>

                    <!-- Highlight Box -->
                    <div v-if="showInnovationSubmission" class="hidden lg:block bg-[#024425] text-white rounded-md p-4 space-y-2.5">
                        <span class="text-[11px] font-bold uppercase tracking-wider text-emerald-300">
                            Wadah Inovator Pringsewu
                        </span>
                        <p class="text-xs text-emerald-50/90 leading-relaxed">
                            Punya gagasan inovasi pelayanan publik, teknologi tepat guna, atau riset lokal? Kirimkan proposal Anda untuk mengikuti ajang inovasi Kabupaten Pringsewu.
                        </p>
                        <button
                            type="button"
                            class="inline-flex items-center gap-1.5 text-xs font-bold text-emerald-300 hover:text-white pt-1 cursor-pointer"
                            @click="openSubmitForm('inovasi_daerah')"
                        >
                            <span>Isi Formulir Pengajuan</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </button>
                    </div>
                </aside>

                <!-- Main Content -->
                <div class="lg:col-span-9 space-y-6">
                    <!-- TAB 1: RINGKASAN & STATISTIK RIDA -->
                    <template v-if="activeSection === 'ringkasan'">
                        <!-- 4 Statistik Riset & Inovasi -->
                        <div class="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
                            <div
                                v-for="(st, i) in ridaStats"
                                :key="i"
                                class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 space-y-1"
                                :style="{ borderTopWidth: '3px', borderTopColor: st.color }"
                            >
                                <span class="block text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                    {{ st.label }}
                                </span>
                                <span class="block text-2xl font-extrabold tabular-nums" :style="{ color: st.color }">
                                    {{ st.value }}
                                </span>
                                <span class="block text-[11px] text-slate-500">{{ st.sub }}</span>
                            </div>
                        </div>

                        <!-- 4 Program Riset & Inovasi Unggulan -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                            <div class="pb-2 border-b border-slate-100">
                                <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                    4 Pilar Ekosistem Riset &amp; Inovasi Kabupaten Pringsewu
                                </h3>
                                <p class="text-xs text-slate-500">
                                    Sinergi BAPPERIDA, perangkat daerah, perguruan tinggi, pelaku UMKM, dan masyarakat inovatif.
                                </p>
                            </div>
                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
                                <button
                                    type="button"
                                    class="text-left p-4 rounded-sm border border-slate-200 bg-slate-50/60 hover:bg-emerald-50/60 hover:border-emerald-300 transition-colors cursor-pointer space-y-1"
                                    @click="activeSection = 'penelitian'"
                                >
                                    <span class="text-xs font-extrabold text-[#024425] flex items-center gap-1.5">
                                        <FlaskConical class="w-4 h-4 text-[#006c3a]" /> Penelitian &amp; Kajian Daerah
                                    </span>
                                    <p class="text-xs text-slate-600">
                                        Kajian ilmiah lintas sektor (pertanian, stunting, UMKM, tata ruang) yang mendukung kebijakan berbasis bukti.
                                    </p>
                                </button>
                                <button
                                    type="button"
                                    class="text-left p-4 rounded-sm border border-slate-200 bg-slate-50/60 hover:bg-emerald-50/60 hover:border-emerald-300 transition-colors cursor-pointer space-y-1"
                                    @click="activeSection = 'layanan'"
                                >
                                    <span class="text-xs font-extrabold text-[#024425] flex items-center gap-1.5">
                                        <Lightbulb class="w-4 h-4 text-[#006c3a]" /> Layanan Inovasi &amp; Klinik HKI
                                    </span>
                                    <p class="text-xs text-slate-600">
                                        Pendampingan pelaporan IID/IGA Kemendagri, pengukuran IDSD BRIN, dan fasilitasi pendaftaran HKI lokal.
                                    </p>
                                </button>
                                <button
                                    type="button"
                                    class="text-left p-4 rounded-sm border border-slate-200 bg-slate-50/60 hover:bg-emerald-50/60 hover:border-emerald-300 transition-colors cursor-pointer space-y-1"
                                    @click="activeSection = 'kompetisi'"
                                >
                                    <span class="text-xs font-extrabold text-[#024425] flex items-center gap-1.5">
                                        <Trophy class="w-4 h-4 text-amber-600" /> Hibah &amp; Kompetisi Inovasi
                                    </span>
                                    <p class="text-xs text-slate-600">
                                        Ajang Pringsewu Innovation Award (PIA) dan kolaborasi riset terapan tingkat Kabupaten Pringsewu.
                                    </p>
                                </button>
                                <button
                                    type="button"
                                    class="text-left p-4 rounded-sm border border-slate-200 bg-slate-50/60 hover:bg-emerald-50/60 hover:border-emerald-300 transition-colors cursor-pointer space-y-1"
                                    @click="activeSection = 'laporan'"
                                >
                                    <span class="text-xs font-extrabold text-[#024425] flex items-center gap-1.5">
                                        <FileText class="w-4 h-4 text-[#0369a1]" /> Repositori Laporan Riset (PDF)
                                    </span>
                                    <p class="text-xs text-slate-600">
                                        Akses terbuka dokumen profil IID, analisis IDSD, dan laporan hasil kelitbangan daerah siap unduh.
                                    </p>
                                </button>
                            </div>
                        </div>

                        <!-- Sorotan Hasil Penelitian Terbaru -->
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                    Sorotan Hasil Penelitian Daerah
                                </h3>
                                <button
                                    type="button"
                                    class="text-xs font-bold text-[#006c3a] hover:underline cursor-pointer"
                                    @click="activeSection = 'penelitian'"
                                >
                                    Lihat Semua →
                                </button>
                            </div>
                            <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
                                <article
                                    v-for="item in penelitianList.slice(0, 3)"
                                    :key="item.id"
                                    class="group bg-white rounded-md border border-slate-200/90 overflow-hidden shadow-2xs hover:shadow-md transition-all cursor-pointer flex flex-col"
                                    @click="selectedItem = item"
                                >
                                    <div class="aspect-[16/10] bg-slate-100 overflow-hidden">
                                        <img
                                            v-if="item.image_path"
                                            :src="item.image_path"
                                            :alt="item.title"
                                            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                                        />
                                        <div v-else class="w-full h-full flex items-center justify-center bg-emerald-50 text-[#024425]">
                                            <FlaskConical class="w-8 h-8 opacity-40" />
                                        </div>
                                    </div>
                                    <div class="p-4 flex-1 flex flex-col justify-between space-y-2">
                                        <div class="space-y-1">
                                            <span class="text-[10px] font-extrabold uppercase text-[#006c3a]">
                                                {{ item.category }} • {{ item.year }}
                                            </span>
                                            <h4 class="text-xs sm:text-sm font-extrabold text-slate-900 group-hover:text-[#024425] line-clamp-2">
                                                {{ item.title }}
                                            </h4>
                                        </div>
                                        <span class="text-[11px] font-bold text-[#024425]">Baca Ringkasan →</span>
                                    </div>
                                </article>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 2: HASIL PENELITIAN (GAMBAR + PDF) -->
                    <template v-else-if="activeSection === 'penelitian'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                            <div>
                                <h3 class="text-sm font-extrabold text-[#024425]">
                                    Hasil Penelitian &amp; Kajian Ilmiah Daerah ({{ filteredPenelitian.length }})
                                </h3>
                                <p class="text-xs text-slate-500">Klik kartu untuk membaca ringkasan atau unduh dokumen lengkap PDF.</p>
                            </div>
                            <div class="relative w-full sm:w-64">
                                <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                <input
                                    v-model="searchQuery"
                                    type="text"
                                    placeholder="Cari judul, bidang, peneliti..."
                                    class="w-full pl-8 pr-3 py-1.5 rounded-sm border border-slate-200 text-xs outline-none focus:border-[#006c3a]"
                                />
                            </div>
                        </div>

                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                            <article
                                v-for="item in filteredPenelitian"
                                :id="`rida-item-${item.id}`"
                                :key="item.id"
                                :class="[
                                    focusedItemId === item.id ? 'ring-2 ring-[#006c3a] border-[#006c3a] shadow-md' : 'border-slate-200/90',
                                    'bg-white rounded-md border shadow-2xs overflow-hidden flex flex-col justify-between transition-all',
                                ]"
                            >
                                <div>
                                    <div class="aspect-[16/9] bg-slate-100 overflow-hidden cursor-pointer" @click="selectedItem = item">
                                        <img
                                            v-if="item.image_path"
                                            :src="item.image_path"
                                            :alt="item.title"
                                            class="w-full h-full object-cover hover:scale-105 transition-transform duration-500"
                                        />
                                        <div v-else class="w-full h-full flex items-center justify-center bg-emerald-50 text-[#024425]">
                                            <FlaskConical class="w-10 h-10 opacity-30" />
                                        </div>
                                    </div>
                                    <div class="p-4 space-y-2">
                                        <div class="flex flex-wrap items-center gap-1.5">
                                            <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">
                                                {{ item.year }}
                                            </span>
                                            <span class="px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] text-[10px] font-bold">
                                                {{ item.category }}
                                            </span>
                                        </div>
                                        <h4 class="text-sm font-extrabold text-slate-900 leading-snug cursor-pointer hover:text-[#024425]" @click="selectedItem = item">
                                            {{ item.title }}
                                        </h4>
                                        <p class="text-[11px] font-semibold text-slate-500 flex items-center gap-1">
                                            <Building2 class="w-3 h-3 text-[#006c3a]" /> {{ item.author_or_opd }}
                                        </p>
                                        <p class="text-xs text-slate-600 line-clamp-3 leading-relaxed">{{ item.summary }}</p>
                                    </div>
                                </div>

                                <div class="px-4 pb-4 pt-2 border-t border-slate-100 flex items-center justify-between gap-2">
                                    <button
                                        type="button"
                                        class="text-xs font-bold text-[#024425] hover:underline cursor-pointer"
                                        @click="selectedItem = item"
                                    >
                                        Lihat Detail
                                    </button>
                                    <a
                                        v-if="item.pdf_path"
                                        :href="item.pdf_path"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold"
                                    >
                                        <Download class="w-3.5 h-3.5" />
                                        <span>Unduh PDF</span>
                                    </a>
                                    <span v-else class="text-[11px] text-slate-400 font-medium">Ringkasan Tersedia</span>
                                </div>
                            </article>
                        </div>
                    </template>

                    <!-- TAB 3: LAYANAN INOVASI -->
                    <template v-else-if="activeSection === 'layanan'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 space-y-4">
                            <div>
                                <h3 class="text-base font-extrabold text-[#024425]">Layanan Pembinaan &amp; Fasilitasi Inovasi</h3>
                                <p class="text-xs sm:text-sm text-slate-600 mt-0.5">
                                    Layanan resmi Bidang RIDA BAPPERIDA Kabupaten Pringsewu bagi OPD, pekon, perguruan tinggi, UMKM, dan masyarakat.
                                </p>
                            </div>
                            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                                <article
                                    v-for="item in layananList"
                                    :id="`rida-item-${item.id}`"
                                    :key="item.id"
                                    :class="[
                                        focusedItemId === item.id ? 'ring-2 ring-[#006c3a] bg-emerald-50/40 shadow-md' : 'border-slate-200/90 bg-slate-50/50',
                                        'rounded-md border p-4 space-y-2.5 border-t-2 border-t-[#006c3a] flex flex-col justify-between transition-all',
                                    ]"
                                >
                                    <div class="space-y-1.5">
                                        <span class="inline-block px-2 py-0.5 rounded-xs bg-emerald-50 border border-emerald-200 text-[#024425] text-[10px] font-bold">
                                            {{ item.category }} • {{ item.status_label }}
                                        </span>
                                        <h4 class="text-sm font-extrabold text-slate-900">{{ item.title }}</h4>
                                        <p class="text-xs text-slate-600 leading-relaxed">{{ item.summary }}</p>
                                    </div>
                                    <div class="pt-2 border-t border-slate-200/70 flex items-center justify-between gap-2 text-[11px]">
                                        <span class="text-slate-500 font-semibold">{{ item.author_or_opd }}</span>
                                        <a
                                            v-if="item.pdf_path"
                                            :href="item.pdf_path"
                                            target="_blank"
                                            class="inline-flex items-center gap-1 font-bold text-[#024425] hover:underline"
                                        >
                                            <Download class="w-3 h-3" /> Panduan PDF
                                        </a>
                                    </div>
                                </article>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 4: HIBAH & KOMPETISI INOVASI -->
                    <template v-else-if="activeSection === 'kompetisi'">
                        <div class="space-y-4">
                            <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div>
                                    <h3 class="text-base font-extrabold text-[#024425]">
                                        Hibah Riset &amp; Kompetisi Inovasi Kabupaten Pringsewu
                                    </h3>
                                    <p class="text-xs text-slate-600 mt-0.5">
                                        Ajang apresiasi dan fasilitasi karya inovatif masyarakat, pelajar, kampus, pekon, serta perangkat daerah.
                                    </p>
                                </div>
                                <button
                                    v-if="showInnovationSubmission"
                                    type="button"
                                    class="inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shrink-0 cursor-pointer"
                                    @click="openSubmitForm('kompetisi_inovasi')"
                                >
                                    <Send class="w-3.5 h-3.5" />
                                    <span>Daftar Kompetisi Sekarang</span>
                                </button>
                            </div>

                            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                                <article
                                    v-for="item in kompetisiList"
                                    :id="`rida-item-${item.id}`"
                                    :key="item.id"
                                    :class="[
                                        focusedItemId === item.id ? 'ring-2 ring-[#006c3a] border-[#006c3a] shadow-md' : 'border-slate-200/90',
                                        'bg-white rounded-md border shadow-2xs overflow-hidden flex flex-col justify-between transition-all',
                                    ]"
                                >
                                    <div>
                                        <div v-if="item.image_path" class="aspect-[16/9] bg-slate-100 overflow-hidden">
                                            <img :src="item.image_path" :alt="item.title" class="w-full h-full object-cover" />
                                        </div>
                                        <div class="p-4 space-y-2">
                                            <div class="flex items-center justify-between gap-2">
                                                <span class="px-2 py-0.5 rounded-xs bg-amber-50 border border-amber-200 text-amber-900 text-[10px] font-extrabold uppercase">
                                                    {{ item.status_label }} • {{ item.year }}
                                                </span>
                                                <span class="text-[10px] font-bold text-slate-400">{{ item.category }}</span>
                                            </div>
                                            <h4 class="text-sm font-extrabold text-slate-900">{{ item.title }}</h4>
                                            <p class="text-xs text-slate-600 leading-relaxed">{{ item.summary }}</p>
                                        </div>
                                    </div>
                                    <div class="px-4 pb-4 pt-2 border-t border-slate-100 flex flex-wrap items-center justify-between gap-2">
                                        <a
                                            v-if="item.pdf_path"
                                            :href="item.pdf_path"
                                            target="_blank"
                                            class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:underline"
                                        >
                                            <Download class="w-3.5 h-3.5" /> Unduh Juknis PDF
                                        </a>
                                        <button
                                            v-if="showInnovationSubmission"
                                            type="button"
                                            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold cursor-pointer ml-auto"
                                            @click="openSubmitForm('kompetisi_inovasi')"
                                        >
                                            <Send class="w-3 h-3" /> Ajukan Proposal
                                        </button>
                                    </div>
                                </article>
                            </div>
                        </div>
                    </template>

                    <!-- TAB 5: UNDUH LAPORAN RISET -->
                    <template v-else-if="activeSection === 'laporan'">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                            <div class="px-5 py-4 border-b border-slate-100">
                                <h3 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                    Unduh Laporan Riset, Kelitbangan, IID &amp; IDSD
                                </h3>
                                <p class="text-xs text-slate-500">
                                    Dokumen publikasi resmi Bidang Riset dan Inovasi Daerah (RIDA) Kabupaten Pringsewu.
                                </p>
                            </div>
                            <ul class="divide-y divide-slate-100">
                                <li
                                    v-for="item in laporanList"
                                    :id="`rida-item-${item.id}`"
                                    :key="item.id"
                                    :class="[
                                        focusedItemId === item.id ? 'bg-emerald-50/70 ring-1 ring-inset ring-[#006c3a]/50' : 'hover:bg-slate-50/70',
                                        'p-4 sm:px-5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-colors',
                                    ]"
                                >
                                    <div class="space-y-1 min-w-0">
                                        <div class="flex flex-wrap items-center gap-1.5">
                                            <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">{{ item.year }}</span>
                                            <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">{{ item.category }}</span>
                                        </div>
                                        <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ item.title }}</h4>
                                        <p class="text-xs text-slate-600">{{ item.summary }}</p>
                                    </div>
                                    <div class="flex items-center gap-2 shrink-0 self-start sm:self-center">
                                        <a
                                            v-if="item.pdf_path"
                                            :href="item.pdf_path"
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold"
                                        >
                                            <Download class="w-3.5 h-3.5" />
                                            <span>Unduh PDF</span>
                                        </a>
                                        <button
                                            v-else
                                            type="button"
                                            class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs border border-slate-200 text-xs font-bold text-slate-600 hover:bg-slate-100 cursor-pointer"
                                            @click="selectedItem = item"
                                        >
                                            <span>Lihat Ringkasan</span>
                                        </button>
                                    </div>
                                </li>
                            </ul>
                        </div>
                    </template>

                    <!-- TAB 6: FORMULIR PENGAJUAN RISET & INOVASI MASYARAKAT / KOMPETISI -->
                    <template v-else-if="activeSection === 'ajukan' && showInnovationSubmission">
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                            <div class="pb-3 border-b border-slate-100">
                                <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                    Formulir Resmi Bidang RIDA BAPPERIDA Pringsewu
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold text-[#024425] mt-0.5">
                                    Pengajuan Riset &amp; Pendaftaran Lomba Inovasi Daerah
                                </h3>
                                <p class="text-xs sm:text-sm text-slate-600 mt-1">
                                    Terbuka bagi masyarakat umum, pelajar/mahasiswa, pelaku UMKM, pemerintah pekon, dan Perangkat Daerah Kabupaten Pringsewu.
                                </p>
                            </div>

                            <div
                                v-if="submittedSuccess"
                                class="rounded-md bg-emerald-50 border border-emerald-200 p-4 flex items-start gap-3"
                            >
                                <CheckCircle2 class="w-5 h-5 text-[#006c3a] shrink-0 mt-0.5" />
                                <div class="space-y-1 text-xs text-[#024425]">
                                    <p class="font-extrabold">Usulan Riset / Inovasi Anda Berhasil Diterima!</p>
                                    <p class="text-slate-700">
                                        Tim kurasi Bidang RIDA BAPPERIDA Kabupaten Pringsewu akan meninjau proposal Anda dan menghubungi melalui email/WhatsApp yang terdaftar.
                                    </p>
                                </div>
                            </div>

                            <form @submit.prevent="submitInnovation" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                                <!-- Honeypot Anti-Bot -->
                                <input v-model="subForm.website_hp" type="text" name="website_hp" tabindex="-1" autocomplete="off" class="hidden" aria-hidden="true" />

                                <div class="md:col-span-6">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Pengajuan *</label>
                                    <select v-model="subForm.submission_type" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                        <option value="kompetisi_inovasi">Pendaftaran Kompetisi / Lomba Inovasi Daerah</option>
                                        <option value="inovasi_daerah">Usulan Inovasi Daerah (Masyarakat / OPD / Pekon)</option>
                                        <option value="usulan_riset">Pengajuan Riset / Kajian Terapan Daerah</option>
                                    </select>
                                </div>
                                <div class="md:col-span-6">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Kategori Pengusul *</label>
                                    <select v-model="subForm.applicant_type" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                        <option value="masyarakat">Masyarakat Umum / Komunitas</option>
                                        <option value="pelajar_mahasiswa">Pelajar / Mahasiswa / Akademisi</option>
                                        <option value="umkm">Pelaku UMKM / Wirausaha</option>
                                        <option value="pekon">Pemerintah Pekon / Kelurahan</option>
                                        <option value="opd">Perangkat Daerah (OPD)</option>
                                    </select>
                                </div>

                                <div class="md:col-span-6">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap Pengusul / Ketua Tim *</label>
                                    <input v-model="subForm.applicant_name" type="text" required placeholder="Nama lengkap sesuai KTP/identitas" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                                </div>
                                <div class="md:col-span-6">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Instansi / Pekon / Sekolah / Kampus</label>
                                    <input v-model="subForm.institution" type="text" placeholder="Contoh: Pekon Wonodadi / UMPRI / SMAN 1 Pringsewu" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                                </div>

                                <div class="md:col-span-6">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Email Aktif *</label>
                                    <input v-model="subForm.email" type="email" required placeholder="nama@email.com" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                                </div>
                                <div class="md:col-span-6">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Nomor WhatsApp / Telepon *</label>
                                    <input v-model="subForm.phone" type="tel" required placeholder="08xxxxxxxxxx" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                                </div>

                                <div class="md:col-span-8">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Judul Karya Inovasi / Usulan Riset *</label>
                                    <input v-model="subForm.title" type="text" required placeholder="Tuliskan judul inovasi atau riset yang singkat dan jelas..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                                </div>
                                <div class="md:col-span-4">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">Bidang / Sektor</label>
                                    <select v-model="subForm.sector" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                        <option value="Pelayanan Publik">Pelayanan Publik</option>
                                        <option value="Pertanian & Perikanan">Pertanian &amp; Perikanan</option>
                                        <option value="Teknologi & Digital">Teknologi &amp; Digital</option>
                                        <option value="UMKM & Ekonomi Kreatif">UMKM &amp; Ekonomi Kreatif</option>
                                        <option value="Kesehatan & Pendidikan">Kesehatan &amp; Pendidikan</option>
                                        <option value="Lingkungan & Energi">Lingkungan &amp; Energi</option>
                                    </select>
                                </div>

                                <div class="md:col-span-12">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">
                                        Ringkasan Masalah, Kebaruan &amp; Manfaat bagi Kabupaten Pringsewu *
                                    </label>
                                    <textarea v-model="subForm.summary" rows="4" required placeholder="Jelaskan latar belakang permasalahan, ide kebaruan inovasi/riset Anda, serta dampak manfaatnya bagi warga Pringsewu (min. 20 karakter)..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                                </div>

                                <div class="md:col-span-12">
                                    <label class="block text-xs font-bold text-slate-700 mb-1">
                                        Lampiran Proposal / Profil Inovasi (PDF, Opsional — Maks 10 MB)
                                    </label>
                                    <div class="flex flex-wrap items-center gap-3">
                                        <label
                                            for="proposal_pdf_upload"
                                            class="inline-flex items-center gap-2 px-4 py-2 rounded-sm bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors"
                                        >
                                            <Upload class="w-3.5 h-3.5" />
                                            <span>{{ pdfFileName ? 'Ganti File PDF' : 'Pilih File Proposal PDF' }}</span>
                                        </label>
                                        <input
                                            id="proposal_pdf_upload"
                                            ref="pdfInputRef"
                                            type="file"
                                            accept="application/pdf,.pdf"
                                            class="hidden"
                                            @change="onSelectProposalPdf"
                                        />
                                        <span class="text-xs text-slate-600 font-medium">
                                            {{ pdfFileName || 'Belum ada file dipilih (format .pdf asli)' }}
                                        </span>
                                    </div>
                                </div>

                                <div class="md:col-span-12 pt-2 flex justify-end">
                                    <button
                                        type="submit"
                                        :disabled="subForm.processing"
                                        class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs sm:text-sm font-bold cursor-pointer disabled:opacity-60"
                                    >
                                        <Loader2 v-if="subForm.processing" class="w-4 h-4 animate-spin" />
                                        <Send v-else class="w-4 h-4" />
                                        <span>Kirim Pengajuan Riset &amp; Inovasi</span>
                                    </button>
                                </div>
                            </form>
                        </div>
                    </template>
                </div>
            </div>
        </section>

        <!-- MODAL DETAIL ITEM PENELITIAN / LAPORAN -->
        <Teleport to="body">
            <div
                v-if="selectedItem"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="selectedItem = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-2xl overflow-hidden flex flex-col max-h-[90vh]">
                    <div class="relative px-6 py-5 bg-[#024425] text-white overflow-hidden">
                        <img
                            src="/images/backgrounds/modal_header_tapis_gajah.jpg"
                            alt=""
                            class="absolute inset-0 w-full h-full object-cover object-center opacity-30 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="absolute inset-0 bg-gradient-to-r from-[#024425]/90 via-[#024425]/70 to-[#024425]/40 pointer-events-none" aria-hidden="true" />
                        <div class="relative z-10 flex items-start justify-between gap-4">
                            <div class="space-y-1">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/20 text-[10px] font-extrabold uppercase">
                                    {{ selectedItem.category }} • {{ selectedItem.year }}
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold leading-snug">{{ selectedItem.title }}</h3>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-sm bg-black/30 hover:bg-black/50 text-white cursor-pointer shrink-0"
                                @click="selectedItem = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-6 overflow-y-auto space-y-4">
                        <img
                            v-if="selectedItem.image_path"
                            :src="selectedItem.image_path"
                            :alt="selectedItem.title"
                            class="w-full max-h-60 object-cover rounded-sm border border-slate-200"
                        />
                        <div class="text-xs text-slate-500 font-semibold flex items-center gap-1.5">
                            <Building2 class="w-4 h-4 text-[#006c3a]" />
                            <span>Peneliti / Pengampu: <strong class="text-slate-800">{{ selectedItem.author_or_opd }}</strong></span>
                        </div>
                        <p class="text-xs sm:text-sm text-slate-700 leading-relaxed whitespace-pre-line">
                            {{ selectedItem.summary }}
                        </p>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200 flex items-center justify-between gap-3">
                        <a
                            v-if="selectedItem.pdf_path"
                            :href="selectedItem.pdf_path"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-[#006c3a] hover:bg-[#024425] text-white text-xs font-bold"
                        >
                            <Download class="w-3.5 h-3.5" />
                            <span>Unduh Dokumen PDF</span>
                            <ExternalLink class="w-3 h-3" />
                        </a>
                        <span v-else class="text-[11px] text-slate-400">File PDF belum dilampirkan.</span>

                        <button
                            type="button"
                            class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="selectedItem = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>
