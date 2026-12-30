<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Home,
    ChevronRight,
    MapPin,
    ShieldCheck,
    FileText,
    Search,
    LogIn,
    CheckCircle2,
    RotateCcw,
    Users,
} from 'lucide-vue-next';

interface PublicSppgItem {
    id: string;
    inspection_number: string | null;
    inspection_date: string;
    sppg_id_code: string;
    sppg_name: string;
    sppg_type: string;
    district_name: string;
    village_name: string | null;
    address: string | null;
    latitude: number | null;
    longitude: number | null;
    beneficiary_count: number;
    score_legalitas_sdm: number;
    score_keamanan_pangan: number;
    score_lahan_keselamatan: number;
    total_score: number;
    grade: string;
    recommendation: string;
    recommendation_reason: string | null;
    kecamatan_verified_at: string | null;
    kabupaten_verified_at: string | null;
}

interface Props {
    audits: PublicSppgItem[];
    summary: {
        total_published: number;
        total_pm: number;
        grade_a: number;
        grade_b: number;
        grade_d: number;
        avg_score: number;
    };
}

const props = defineProps<Props>();

const searchQuery = ref('');
const selectedDistrict = ref('Semua');
const selectedGrade = ref('Semua');
const selectedSppg = ref<PublicSppgItem | null>(props.audits[0] ?? null);

const districts = computed(() => {
    const set = new Set<string>();
    for (const a of props.audits) set.add(a.district_name);
    return ['Semua', ...Array.from(set).sort()];
});

const filteredAudits = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.audits.filter((a) => {
        const mQ =
            !q ||
            a.sppg_name.toLowerCase().includes(q) ||
            a.district_name.toLowerCase().includes(q) ||
            a.sppg_id_code.toLowerCase().includes(q);
        const mD = selectedDistrict.value === 'Semua' || a.district_name === selectedDistrict.value;
        const mG = selectedGrade.value === 'Semua' || a.grade === selectedGrade.value;
        return mQ && mD && mG;
    });
});

const recLabel = (rec: string) => {
    if (rec === 'layak_dilanjutkan') return 'Layak Dilanjutkan';
    if (rec === 'layak_dengan_perbaikan') return 'Layak Dengan Perbaikan';
    return 'Perlu Perbaikan Menyeluruh';
};

const gradeColor = (grade: string) => {
    if (grade === 'Grade A') return '#024425';
    if (grade === 'Grade B') return '#D97706';
    return '#DC2626';
};

const mapRef = ref<HTMLElement | null>(null);
let map: L.Map | null = null;

const resetMap = () => {
    if (map) map.setView([-5.358, 104.985], 11);
};

const focusOnMap = (a: PublicSppgItem) => {
    selectedSppg.value = a;
    if (map && a.latitude != null && a.longitude != null) {
        map.flyTo([a.latitude, a.longitude], 14, { duration: 0.7 });
    }
};

onMounted(async () => {
    if (!mapRef.value) return;
    map = L.map(mapRef.value, { center: [-5.358, 104.985], zoom: 11, scrollWheelZoom: false });
    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '&copy; OpenStreetMap',
        maxZoom: 18,
    }).addTo(map);

    try {
        const kecRes = await fetch('/geojson/kecamatan.geojson');
        if (kecRes.ok && map) {
            const kecData = await kecRes.json();
            L.geoJSON(kecData, {
                style: { color: '#006c3a', weight: 1.3, dashArray: '4,4', fillOpacity: 0.05, fillColor: '#10b981' },
                onEachFeature: (feature: any, layer: L.Layer) => {
                    const nm = feature?.properties?.nm_kecamatan || feature?.properties?.NAMOBJ || 'Kecamatan';
                    layer.bindTooltip(`Kec. ${nm}`, { sticky: true, direction: 'center' });
                },
            }).addTo(map);
        }
    } catch {
        // ignore
    }

    try {
        const kabRes = await fetch('/geojson/kabupaten.geojson');
        if (kabRes.ok && map) {
            const kabData = await kabRes.json();
            L.geoJSON(kabData, {
                interactive: false,
                style: { color: '#024425', weight: 2.5, fillOpacity: 0 },
            }).addTo(map);
        }
    } catch {
        // ignore
    }

    for (const a of props.audits) {
        if (a.latitude == null || a.longitude == null) continue;
        const m = L.circleMarker([a.latitude, a.longitude], {
            radius: 10,
            fillColor: gradeColor(a.grade),
            color: '#ffffff',
            weight: 2.5,
            fillOpacity: 0.94,
        }).addTo(map);
        m.bindTooltip(
            `<strong>${a.sppg_name}</strong><br/>Skor: <strong>${a.total_score.toFixed(1)}% (${a.grade})</strong>`,
            { direction: 'top' }
        );
        m.on('click', () => {
            selectedSppg.value = a;
        });
    }
});

onUnmounted(() => {
    if (map) {
        map.remove();
        map = null;
    }
});
</script>

<template>
    <Head>
        <title>Audit Kelayakan SPPG (MBG) &amp; Peta Sebaran - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Pantau peta sebaran real-time, skor kelayakan 14 indikator BGN, dan unduh formulir PDF resmi hasil audit SPPG Program Makan Bergizi Gratis (MBG) Kabupaten Pringsewu."
        />
    </Head>

    <PublicLayout title="Audit Kelayakan SPPG (MBG)">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300" />
                    <Link href="/layanan" class="hover:text-[#024425] font-medium">Layanan</Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300" />
                    <span class="font-bold text-[#024425]" aria-current="page">Audit SPPG (MBG)</span>
                </nav>
            </div>
        </div>

        <!-- Soft Editorial Header -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-13">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-25 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2.5 max-w-2xl">
                    <span class="block text-xs font-extrabold uppercase tracking-[0.16em] text-[#006c3a]">
                        Satgas Percepatan Program Makan Bergizi Gratis (MBG)
                    </span>
                    <h1 class="text-2xl sm:text-4xl font-extrabold tracking-tight text-[#024425] leading-tight">
                        Peta Sebaran &amp; Hasil Audit Kelayakan SPPG
                    </h1>
                    <p class="text-sm sm:text-base text-slate-600 leading-relaxed">
                        Transparansi real-time hasil penilaian kelayakan operasional 14 indikator BGN yang telah melalui validasi bertingkat Kecamatan dan Kabupaten Pringsewu.
                    </p>
                </div>

                <Link
                    href="/auth/signin"
                    class="nav-gloss inline-flex items-center justify-center gap-2 px-5 py-3 rounded-xl bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-sm transition-colors self-start lg:self-auto shrink-0"
                >
                    <LogIn class="w-4 h-4" />
                    <span>Masuk Pengelola SPPG / Operator</span>
                </Link>
            </div>
        </section>

        <main class="py-10 sm:py-14 bg-[#F8FAFC]">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-8">
                <!-- KPI Summary -->
                <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                    <div class="bg-white rounded-xl border border-slate-200/80 p-5 shadow-2xs">
                        <span class="text-xs font-bold text-slate-500">SPPG Terverifikasi Sah</span>
                        <p class="text-2xl sm:text-3xl font-extrabold text-[#024425] mt-1 tabular-nums">{{ props.summary.total_published }}</p>
                        <span class="text-[11px] text-slate-500">Validasi 3 tingkat selesai</span>
                    </div>
                    <div class="bg-white rounded-xl border border-slate-200/80 p-5 shadow-2xs">
                        <span class="text-xs font-bold text-slate-500">Rata-rata Skor Kelayakan</span>
                        <p class="text-2xl sm:text-3xl font-extrabold text-[#006c3a] mt-1 tabular-nums">{{ props.summary.avg_score }}%</p>
                        <span class="text-[11px] text-slate-500">Standar 14 Indikator BGN</span>
                    </div>
                    <div class="bg-white rounded-xl border border-slate-200/80 p-5 shadow-2xs">
                        <span class="text-xs font-bold text-slate-500">Dapur Predikat Grade A</span>
                        <p class="text-2xl sm:text-3xl font-extrabold text-emerald-700 mt-1 tabular-nums">{{ props.summary.grade_a }}</p>
                        <span class="text-[11px] text-slate-500">Skor &ge; 85% (Layak Penuh)</span>
                    </div>
                    <div class="bg-white rounded-xl border border-slate-200/80 p-5 shadow-2xs">
                        <span class="text-xs font-bold text-slate-500">Kapasitas Penerima Manfaat</span>
                        <p class="text-2xl sm:text-3xl font-extrabold text-slate-900 mt-1 tabular-nums">{{ props.summary.total_pm.toLocaleString('id-ID') }}</p>
                        <span class="text-[11px] text-slate-500">Porsi bergizi per hari</span>
                    </div>
                </div>

                <!-- REAL-TIME SPATIAL MAP + LIVE AUDIT CONCLUSION PANEL -->
                <section class="bg-white rounded-2xl border border-slate-200/90 shadow-xs overflow-hidden">
                    <div class="px-5 sm:px-6 py-4 border-b border-slate-100 flex flex-wrap items-center justify-between gap-3">
                        <div class="flex items-center gap-2">
                            <MapPin class="w-4 h-4 text-[#006c3a]" />
                            <h2 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                Peta Spasial Persebaran &amp; Kesimpulan Audit SPPG (Real-Time)
                            </h2>
                        </div>
                        <button type="button" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-slate-200 bg-slate-50 hover:bg-slate-100 text-xs font-bold text-slate-700 cursor-pointer" @click="resetMap">
                            <RotateCcw class="w-3.5 h-3.5" />
                            <span>Reset Peta</span>
                        </button>
                    </div>

                    <div class="grid grid-cols-1 lg:grid-cols-12">
                        <div class="lg:col-span-8 relative">
                            <div ref="mapRef" class="w-full h-[380px] sm:h-[430px] z-10" />
                            <div class="absolute bottom-3 left-3 z-[400] bg-white/95 rounded-lg border border-slate-200 shadow-md px-3 py-2 text-[10px] space-y-1 pointer-events-none">
                                <span class="block font-extrabold uppercase text-[#024425]">Legenda Kesimpulan Audit</span>
                                <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-full bg-[#024425]" /><span>Grade A (&ge;85%) — Layak Dilanjutkan</span></div>
                                <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-full bg-amber-600" /><span>Grade B (70-84%) — Layak Dengan Perbaikan</span></div>
                                <div class="flex items-center gap-1.5"><span class="w-2.5 h-2.5 rounded-full bg-rose-600" /><span>Grade D (&lt;70%) — Tidak Layak</span></div>
                            </div>
                        </div>

                        <div class="lg:col-span-4 p-5 sm:p-6 bg-slate-50/70 border-t lg:border-t-0 lg:border-l border-slate-100 flex flex-col justify-between space-y-5">
                            <div v-if="selectedSppg" class="space-y-4">
                                <div>
                                    <span class="inline-flex items-center gap-1 text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                        <CheckCircle2 class="w-3.5 h-3.5" />
                                        Tervalidasi Kecamatan &amp; Kabupaten
                                    </span>
                                    <h3 class="text-base font-extrabold text-slate-900 mt-1 leading-snug">{{ selectedSppg.sppg_name }}</h3>
                                    <p class="text-xs text-slate-500 mt-0.5">
                                        Kec. {{ selectedSppg.district_name }} <span v-if="selectedSppg.village_name">• Pekon {{ selectedSppg.village_name }}</span>
                                    </p>
                                </div>

                                <div class="p-4 rounded-xl bg-white border border-emerald-200/80 flex items-center justify-between">
                                    <div>
                                        <span class="block text-[10px] font-bold uppercase text-slate-400">Kesimpulan Audit</span>
                                        <strong class="text-xs text-[#024425]">{{ recLabel(selectedSppg.recommendation) }}</strong>
                                    </div>
                                    <div class="text-right">
                                        <div class="text-2xl font-black text-[#024425] tabular-nums leading-none">{{ selectedSppg.total_score.toFixed(1) }}%</div>
                                        <span class="text-[11px] font-extrabold text-[#006c3a]">{{ selectedSppg.grade }}</span>
                                    </div>
                                </div>

                                <div class="grid grid-cols-3 gap-2 text-center text-[11px]">
                                    <div class="bg-white rounded-lg border border-slate-200 p-2">
                                        <span class="block text-[9px] font-bold text-slate-400">Legal/SDM</span>
                                        <strong class="text-[#024425] tabular-nums">{{ selectedSppg.score_legalitas_sdm }}%</strong>
                                    </div>
                                    <div class="bg-white rounded-lg border border-slate-200 p-2">
                                        <span class="block text-[9px] font-bold text-slate-400">Pangan</span>
                                        <strong class="text-[#024425] tabular-nums">{{ selectedSppg.score_keamanan_pangan }}%</strong>
                                    </div>
                                    <div class="bg-white rounded-lg border border-slate-200 p-2">
                                        <span class="block text-[9px] font-bold text-slate-400">Lahan/K3</span>
                                        <strong class="text-[#024425] tabular-nums">{{ selectedSppg.score_lahan_keselamatan }}%</strong>
                                    </div>
                                </div>

                                <p v-if="selectedSppg.recommendation_reason" class="text-xs text-slate-600 leading-relaxed bg-white p-3 rounded-lg border border-slate-200/80">
                                    {{ selectedSppg.recommendation_reason }}
                                </p>
                            </div>

                            <div v-if="selectedSppg" class="pt-2">
                                <a
                                    :href="`/audit-sppg/${selectedSppg.id}/pdf`"
                                    target="_blank"
                                    class="nav-gloss w-full inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-xl bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-xs transition-colors"
                                >
                                    <FileText class="w-4 h-4" />
                                    <span>Unduh Formulir Hasil Audit (PDF)</span>
                                </a>
                            </div>
                        </div>
                    </div>
                </section>

                <!-- PUBLIC DIRECTORY LIST -->
                <section class="space-y-4">
                    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <h2 class="text-lg font-extrabold text-[#024425]">
                            Direktori SPPG Terbit Publik ({{ filteredAudits.length }})
                        </h2>
                        <div class="flex flex-wrap items-center gap-2">
                            <div class="relative">
                                <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                <input v-model="searchQuery" type="text" placeholder="Cari dapur SPPG..." class="pl-8 pr-3 py-2 rounded-xl border border-slate-200 bg-white text-xs outline-none focus:border-[#006c3a]" />
                            </div>
                            <select v-model="selectedDistrict" class="px-3 py-2 rounded-xl border border-slate-200 bg-white text-xs">
                                <option v-for="d in districts" :key="d" :value="d">{{ d === 'Semua' ? 'Semua Kecamatan' : `Kec. ${d}` }}</option>
                            </select>
                            <select v-model="selectedGrade" class="px-3 py-2 rounded-xl border border-slate-200 bg-white text-xs">
                                <option value="Semua">Semua Grade</option>
                                <option value="Grade A">Grade A</option>
                                <option value="Grade B">Grade B</option>
                                <option value="Grade D">Grade D</option>
                            </select>
                        </div>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
                        <article
                            v-for="a in filteredAudits"
                            :key="a.id"
                            class="bg-white rounded-2xl border border-slate-200/85 hover:border-[#006c3a]/50 hover:shadow-md transition-all p-5 flex flex-col justify-between space-y-4"
                        >
                            <div class="space-y-2.5">
                                <div class="flex items-center justify-between gap-2">
                                    <span class="text-[10px] font-extrabold uppercase tracking-wider px-2.5 py-0.5 rounded-full bg-emerald-50 text-[#024425] border border-emerald-200">
                                        Kec. {{ a.district_name }}
                                    </span>
                                    <span class="text-xs font-black text-[#024425] tabular-nums">
                                        {{ a.total_score.toFixed(1) }}% • {{ a.grade }}
                                    </span>
                                </div>
                                <h3 class="text-sm sm:text-base font-extrabold text-slate-900 leading-snug">
                                    {{ a.sppg_name }}
                                </h3>
                                <p class="text-xs text-slate-600 line-clamp-2">
                                    {{ a.recommendation_reason || recLabel(a.recommendation) }}
                                </p>
                                <div class="flex items-center gap-3 text-[11px] text-slate-500 pt-1">
                                    <span class="inline-flex items-center gap-1"><Users class="w-3.5 h-3.5 text-[#006c3a]" />{{ a.beneficiary_count.toLocaleString('id-ID') }} PM/hari</span>
                                    <span class="inline-flex items-center gap-1"><ShieldCheck class="w-3.5 h-3.5 text-[#006c3a]" />{{ a.sppg_type }}</span>
                                </div>
                            </div>

                            <div class="pt-3 border-t border-slate-100 flex items-center justify-between gap-2">
                                <button type="button" class="inline-flex items-center gap-1 text-xs font-bold text-[#006c3a] hover:text-[#024425] cursor-pointer" @click="focusOnMap(a)">
                                    <MapPin class="w-3.5 h-3.5" />
                                    <span>Lihat di Peta</span>
                                </button>
                                <a :href="`/audit-sppg/${a.id}/pdf`" target="_blank" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold transition-colors">
                                    <FileText class="w-3.5 h-3.5" />
                                    <span>Unduh PDF</span>
                                </a>
                            </div>
                        </article>
                    </div>
                </section>
            </div>
        </main>
    </PublicLayout>
</template>
