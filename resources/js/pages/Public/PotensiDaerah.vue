<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Home,
    ChevronRight,
    Sprout,
    Fish,
    Store,
    Mountain,
    MapPin,
    PlayCircle,
    Image as ImageIcon,
    ArrowRight,
    TrendingUp,
    Sparkles,
    RotateCcw,
    X,
    ZoomIn,
} from 'lucide-vue-next';

interface PotentialItem {
    id: string;
    sector: 'pertanian' | 'perikanan' | 'umkm' | 'pariwisata' | string;
    title: string;
    district_name: string;
    summary: string;
    details: string;
    metric_label: string | null;
    metric_value: string | null;
    investment_opportunity: string | null;
    image_path: string | null;
    latitude: number | null;
    longitude: number | null;
    sort_order: number;
}

interface PotentialMediaItem {
    id: string;
    media_type: 'video' | 'photo' | string;
    sector: string;
    title: string;
    caption: string | null;
    youtube_url: string | null;
    image_path: string | null;
    sort_order: number;
}

interface GisDistrictItem {
    id: string;
    name: string;
    featured_potential: string;
}

interface GisPointSync {
    id: string;
    name: string;
    category: string;
    district_name: string;
    latitude: number;
    longitude: number;
    address: string;
    description: string | null;
}

interface Props {
    potentials: PotentialItem[];
    media: PotentialMediaItem[];
    districts: GisDistrictItem[];
    gisPoints?: GisPointSync[];
}

const props = defineProps<Props>();

const activeSector = ref<'all' | 'pertanian' | 'perikanan' | 'umkm' | 'pariwisata'>('all');
const selectedPotential = ref<PotentialItem | null>(null);
const lightboxPhoto = ref<PotentialMediaItem | null>(null);

onMounted(() => {
    if (typeof window === 'undefined') return;
    const params = new URLSearchParams(window.location.search);
    const sektor = params.get('sektor')?.trim() as any;
    if (['pertanian', 'perikanan', 'umkm', 'pariwisata'].includes(sektor)) {
        activeSector.value = sektor;
    }
    const itemId = params.get('item')?.trim();
    if (itemId) {
        const found = props.potentials.find((p) => p.id === itemId);
        if (found) {
            if (['pertanian', 'perikanan', 'umkm', 'pariwisata'].includes(found.sector)) {
                activeSector.value = found.sector as any;
            }
            selectedPotential.value = found;
        }
    }
});

const videos = computed(() => props.media.filter((m) => m.media_type === 'video'));
const photos = computed(() => props.media.filter((m) => m.media_type === 'photo'));
const activeVideoIndex = ref(0);
const activeVideo = computed(() => videos.value[activeVideoIndex.value] ?? videos.value[0] ?? null);

const filteredPotentials = computed(() => {
    if (activeSector.value === 'all') return props.potentials;
    return props.potentials.filter((p) => p.sector === activeSector.value);
});

// 4 Widget Berwarna Elegan (Sesuai 4 Sektor Utama Kabupaten Pringsewu)
const sectorWidgets = computed(() => [
    {
        key: 'pertanian' as const,
        title: 'Pertanian & Pangan',
        stat: 'Surplus Beras',
        sub: 'Irigasi Way Sekampung & Padi Organik',
        gradient: 'from-[#024425] to-[#006c3a]',
        markerColor: '#006c3a',
        icon: Sprout,
        count: props.potentials.filter((p) => p.sector === 'pertanian').length,
    },
    {
        key: 'perikanan' as const,
        title: 'Perikanan Air Tawar',
        stat: 'Sentra Lampung',
        sub: 'Nila, Lele, Gurame & Mas Pagelaran',
        gradient: 'from-[#0369a1] to-[#0284c7]',
        markerColor: '#0284c7',
        icon: Fish,
        count: props.potentials.filter((p) => p.sector === 'perikanan').length,
    },
    {
        key: 'umkm' as const,
        title: 'UMKM & Ekonomi Kreatif',
        stat: '11.215+ Unit',
        sub: 'Olahan Pangan, Kriya & Wastra Tapis',
        gradient: 'from-[#b45309] to-[#d97706]',
        markerColor: '#d97706',
        icon: Store,
        count: props.potentials.filter((p) => p.sector === 'umkm').length,
    },
    {
        key: 'pariwisata' as const,
        title: 'Pariwisata & Investasi',
        stat: '3+ Destinasi Ikonik',
        sub: 'Way Sekampung, Talang Indah & Pangonan',
        gradient: 'from-[#1e3a8a] to-[#2563eb]',
        markerColor: '#2563eb',
        icon: Mountain,
        count: props.potentials.filter((p) => p.sector === 'pariwisata').length,
    },
]);

const sectorMeta = (sec: string) => {
    const found = sectorWidgets.value.find((w) => w.key === sec);
    return found ?? sectorWidgets.value[0];
};

const toYoutubeEmbed = (raw?: string | null): string | null => {
    if (!raw) return null;
    try {
        const u = new URL(raw.startsWith('http') ? raw : `https://${raw}`);
        const host = u.hostname.toLowerCase().replace(/^www\./, '');
        let id = '';
        if (host === 'youtu.be') {
            id = u.pathname.split('/').filter(Boolean)[0] ?? '';
        } else if (u.pathname.startsWith('/embed/')) {
            id = u.pathname.split('/').filter(Boolean)[1] ?? '';
        } else if (u.pathname.startsWith('/shorts/')) {
            id = u.pathname.split('/').filter(Boolean)[1] ?? '';
        } else {
            id = u.searchParams.get('v') ?? '';
        }
        return /^[a-zA-Z0-9_-]{6,20}$/.test(id) ? `https://www.youtube.com/embed/${id}` : null;
    } catch {
        return null;
    }
};

// --- LIVE LEAFLET WEBGIS PETA POTENSI DAERAH ---
const mapEl = ref<HTMLDivElement | null>(null);
const mapLoading = ref(true);
let map: L.Map | null = null;
let borderLayer: L.GeoJSON | null = null;
let markersGroup: L.LayerGroup | null = null;

const renderMarkers = () => {
    if (!map || !markersGroup) return;
    markersGroup.clearLayers();

    for (const p of filteredPotentials.value) {
        if (p.latitude == null || p.longitude == null) continue;
        const meta = sectorMeta(p.sector);
        const icon = L.divIcon({
            className: 'potensi-marker',
            html: `<div style="width:18px;height:18px;border-radius:9999px;background:${meta.markerColor};border:3px solid #ffffff;box-shadow:0 3px 8px rgba(15,23,42,0.4);"></div>`,
            iconSize: [18, 18],
            iconAnchor: [9, 9],
        });

        const safeTitle = p.title.replace(/</g, '&lt;');
        const safeMetric = (p.metric_value || '').replace(/</g, '&lt;');
        const popupHtml = `
            <div style="font-family:'Plus Jakarta Sans',sans-serif;min-width:200px;max-width:250px;">
                <span style="display:inline-block;font-size:10px;font-weight:800;text-transform:uppercase;color:${meta.markerColor};margin-bottom:2px;">${meta.title} • Kec. ${p.district_name}</span>
                <div style="font-size:13px;font-weight:800;color:#0f172a;line-height:1.3;margin-bottom:4px;">${safeTitle}</div>
                ${safeMetric ? `<div style="font-size:11px;font-weight:700;color:#024425;margin-bottom:4px;">${safeMetric}</div>` : ''}
                <div style="font-size:11px;color:#475569;line-height:1.45;">${p.summary.slice(0, 110)}...</div>
            </div>
        `;

        L.marker([p.latitude, p.longitude], { icon })
            .bindPopup(popupHtml)
            .addTo(markersGroup);
    }

    // Sinkronisasi 2 arah: tampilkan juga titik GIS manual dengan kategori 4 sektor potensi daerah
    for (const gp of props.gisPoints ?? []) {
        const mappedSector =
            gp.category === 'wisata'
                ? 'pariwisata'
                : gp.category === 'ekonomi'
                  ? 'umkm'
                  : gp.category;
        if (!['pertanian', 'perikanan', 'umkm', 'pariwisata'].includes(mappedSector)) continue;
        if (activeSector.value !== 'all' && activeSector.value !== mappedSector) continue;

        const isDup = props.potentials.some(
            (p) =>
                p.latitude != null &&
                p.longitude != null &&
                Math.abs(p.latitude - gp.latitude) < 0.0005 &&
                Math.abs(p.longitude - gp.longitude) < 0.0005
        );
        if (isDup) continue;

        const meta = sectorMeta(mappedSector);
        const icon = L.divIcon({
            className: 'potensi-marker',
            html: `<div style="width:16px;height:16px;border-radius:9999px;background:${meta.markerColor};border:2.5px solid #ffffff;box-shadow:0 2px 6px rgba(15,23,42,0.35);"></div>`,
            iconSize: [16, 16],
            iconAnchor: [8, 8],
        });
        const safeName = gp.name.replace(/</g, '&lt;');
        const safeDesc = (gp.description || gp.address || '').replace(/</g, '&lt;');
        L.marker([gp.latitude, gp.longitude], { icon })
            .bindPopup(
                `<div style="font-family:'Plus Jakarta Sans',sans-serif;min-width:190px;max-width:240px;">
                    <span style="display:inline-block;font-size:10px;font-weight:800;text-transform:uppercase;color:${meta.markerColor};margin-bottom:2px;">WebGIS • Kec. ${gp.district_name}</span>
                    <div style="font-size:13px;font-weight:800;color:#0f172a;line-height:1.3;margin-bottom:4px;">${safeName}</div>
                    <div style="font-size:11px;color:#475569;line-height:1.45;">${safeDesc}</div>
                </div>`
            )
            .addTo(markersGroup);
    }
};

const resetMap = () => {
    if (!map) return;
    if (borderLayer) {
        map.fitBounds(borderLayer.getBounds(), { padding: [18, 18] });
    } else {
        map.setView([-5.358, 104.975], 11);
    }
};

onMounted(async () => {
    if (!mapEl.value) return;

    map = L.map(mapEl.value, {
        center: [-5.358, 104.975],
        zoom: 11,
        scrollWheelZoom: false,
    });

    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '&copy; OpenStreetMap contributors',
        maxZoom: 18,
        className: 'osm-clean-tiles',
    }).addTo(map);

    markersGroup = L.layerGroup().addTo(map);

    try {
        const [kecRes, kabRes] = await Promise.all([
            fetch('/geojson/kecamatan.geojson'),
            fetch('/geojson/kabupaten.geojson'),
        ]);

        if (kecRes.ok) {
            const kecData = await kecRes.json();
            L.geoJSON(kecData, {
                style: {
                    fillColor: '#006c3a',
                    weight: 1.2,
                    color: '#ffffff',
                    fillOpacity: 0.22,
                },
                onEachFeature: (feature, layer) => {
                    const nm = (feature.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan || '';
                    if (nm) {
                        layer.bindTooltip(`Kecamatan ${nm}`, { sticky: true, className: 'bapperida-pot-tooltip' });
                    }
                },
            }).addTo(map);
        }

        if (kabRes.ok) {
            const kabData = await kabRes.json();
            borderLayer = L.geoJSON(kabData, {
                style: { color: '#024425', weight: 2.2, fillOpacity: 0, dashArray: '4 3' },
                interactive: false,
            }).addTo(map);
            map.fitBounds(borderLayer.getBounds(), { padding: [18, 18] });
        }
    } catch {
        // fallback already centered
    } finally {
        mapLoading.value = false;
        renderMarkers();
    }
});

onUnmounted(() => {
    if (map) {
        map.remove();
        map = null;
    }
});

watch(activeSector, () => {
    renderMarkers();
});
</script>

<template>
    <Head>
        <title>Potensi Daerah & Peluang Investasi - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Pemetaan potensi unggulan daerah Kabupaten Pringsewu: pertanian padi & organik, perikanan budidaya air tawar, UMKM & wastra Tapis, pariwisata Bendungan Way Sekampung, Talang Indah, dan peluang investasi."
        />
    </Head>

    <PublicLayout title="Potensi Daerah">
        <!-- Breadcrumb -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="font-bold text-[#024425]" aria-current="page">
                        Potensi Daerah
                    </span>
                </nav>
            </div>
        </div>

        <!-- Editorial Header -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-10 sm:py-12">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 space-y-2.5 max-w-4xl">
                <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                    <Sparkles class="w-3.5 h-3.5" />
                    <span>Profil Keunggulan Wilayah &amp; Peluang Investasi</span>
                </span>
                <h1 class="text-2xl sm:text-3xl lg:text-4xl font-extrabold text-[#024425] tracking-tight leading-tight">
                    Potensi Daerah Kabupaten Pringsewu
                </h1>
                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed max-w-3xl">
                    Eksplorasi potensi unggulan berbasis data BPS dan profil wilayah Kabupaten Pringsewu: mulai dari lumbung pangan irigasi Way Sekampung, sentra perikanan budidaya air tawar terbesar Lampung, klaster 11.200+ UMKM, hingga destinasi wisata alam dan peluang investasi strategis.
                </p>
            </div>
        </section>

        <!-- MAIN BODY -->
        <div class="bg-[#F8FAFC] py-10 sm:py-12 space-y-12">
            <!-- 1. EMPAT WIDGET BERWARNA SEKTOR POTENSI UNGGULAN -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 space-y-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h2 class="text-base sm:text-lg font-extrabold text-[#024425]">
                        4 Pilar Sektor Potensi Unggulan Daerah
                    </h2>
                    <button
                        v-if="activeSector !== 'all'"
                        type="button"
                        class="text-xs font-bold text-[#006c3a] hover:underline cursor-pointer"
                        @click="activeSector = 'all'"
                    >
                        Tampilkan Semua Sektor
                    </button>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                    <button
                        v-for="w in sectorWidgets"
                        :key="w.key"
                        type="button"
                        :class="[
                            `bg-gradient-to-br ${w.gradient}`,
                            activeSector === w.key ? 'ring-4 ring-[#024425]/25 -translate-y-1' : 'hover:-translate-y-0.5',
                            'text-left rounded-md p-5 text-white shadow-md hover:shadow-lg transition-all duration-200 cursor-pointer flex flex-col justify-between gap-4 relative overflow-hidden group',
                        ]"
                        @click="activeSector = activeSector === w.key ? 'all' : w.key"
                    >
                        <div class="flex items-start justify-between gap-2">
                            <div class="w-10 h-10 rounded-sm bg-white/15 backdrop-blur-xs flex items-center justify-center shrink-0">
                                <component :is="w.icon" class="w-5 h-5 text-white" />
                            </div>
                            <span class="px-2 py-0.5 rounded-xs bg-black/20 text-[10px] font-bold uppercase tracking-wider">
                                {{ w.count }} Sorotan
                            </span>
                        </div>

                        <div class="space-y-1">
                            <span class="block text-xs font-bold text-white/85">
                                {{ w.title }}
                            </span>
                            <span class="block text-xl sm:text-2xl font-extrabold tracking-tight leading-tight">
                                {{ w.stat }}
                            </span>
                            <span class="block text-[11px] text-white/80 leading-snug pt-0.5">
                                {{ w.sub }}
                            </span>
                        </div>
                    </button>
                </div>
            </section>

            <!-- 2. PETA POTENSI DAERAH (WEBGIS) + GALERI VIDEO YOUTUBE -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 grid grid-cols-1 lg:grid-cols-12 gap-6 items-stretch">
                <!-- Peta Potensi Daerah (7 cols) -->
                <div class="lg:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden flex flex-col">
                    <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between gap-2">
                        <div>
                            <span class="text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                WebGIS Persebaran Potensi
                            </span>
                            <h2 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                Peta Potensi Daerah Kabupaten Pringsewu
                            </h2>
                        </div>
                        <div class="flex items-center gap-1.5">
                            <button
                                type="button"
                                class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-slate-200 bg-slate-50 hover:bg-emerald-50 text-[11px] font-bold text-[#024425] cursor-pointer"
                                @click="resetMap"
                            >
                                <RotateCcw class="w-3 h-3 text-[#006c3a]" /> Reset
                            </button>
                            <Link
                                href="/gis"
                                class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold"
                            >
                                WebGIS <ArrowRight class="w-3 h-3" />
                            </Link>
                        </div>
                    </div>

                    <div class="relative h-[340px] sm:h-[380px] flex-1 bg-slate-100">
                        <div ref="mapEl" class="w-full h-full z-10" />
                        <div
                            v-if="mapLoading"
                            class="absolute inset-0 z-20 bg-white/80 flex items-center justify-center text-xs font-bold text-[#024425]"
                        >
                            Memuat Peta Potensi Kabupaten Pringsewu...
                        </div>
                    </div>

                    <div class="px-4 py-2.5 bg-slate-50 border-t border-slate-100 flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px] font-semibold text-slate-600">
                        <span v-for="w in sectorWidgets" :key="`leg-${w.key}`" class="inline-flex items-center gap-1.5">
                            <span class="w-2.5 h-2.5 rounded-full" :style="{ backgroundColor: w.markerColor }" />
                            <span>{{ w.title }}</span>
                        </span>
                    </div>
                </div>

                <!-- Galeri Video Potensi YouTube (5 cols) -->
                <div class="lg:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden flex flex-col">
                    <div class="px-5 py-4 border-b border-slate-100 flex items-center gap-2">
                        <PlayCircle class="w-4 h-4 text-[#006c3a]" />
                        <div>
                            <span class="block text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                                Dokumentasi Visual (YouTube)
                            </span>
                            <h2 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                Galeri Video Potensi Daerah
                            </h2>
                        </div>
                    </div>

                    <div v-if="activeVideo" class="p-4 sm:p-5 space-y-4 flex-1 flex flex-col justify-between">
                        <div class="space-y-3">
                            <div class="relative aspect-video rounded-md overflow-hidden bg-slate-900 border border-slate-200">
                                <iframe
                                    v-if="toYoutubeEmbed(activeVideo.youtube_url)"
                                    :src="toYoutubeEmbed(activeVideo.youtube_url)!"
                                    :title="activeVideo.title"
                                    class="absolute inset-0 w-full h-full border-0"
                                    loading="lazy"
                                    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                                    allowfullscreen
                                />
                            </div>
                            <div>
                                <h3 class="text-sm font-extrabold text-slate-900 leading-snug">
                                    {{ activeVideo.title }}
                                </h3>
                                <p v-if="activeVideo.caption" class="text-xs text-slate-500 mt-1 leading-relaxed">
                                    {{ activeVideo.caption }}
                                </p>
                            </div>
                        </div>

                        <!-- Video Playlist Switcher -->
                        <div v-if="videos.length > 1" class="pt-3 border-t border-slate-100 space-y-1.5">
                            <span class="block text-[10px] font-extrabold uppercase tracking-wider text-slate-400">
                                Pilih Video Lainnya
                            </span>
                            <button
                                v-for="(vid, idx) in videos"
                                :key="vid.id"
                                type="button"
                                :class="[
                                    activeVideoIndex === idx
                                        ? 'bg-emerald-50 border-emerald-300 text-[#024425] font-bold'
                                        : 'bg-slate-50 border-slate-200 text-slate-600 hover:bg-slate-100 font-medium',
                                    'w-full px-3 py-2 rounded-xs border text-xs text-left flex items-center gap-2 transition-colors cursor-pointer',
                                ]"
                                @click="activeVideoIndex = idx"
                            >
                                <PlayCircle class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                <span class="truncate">{{ vid.title }}</span>
                            </button>
                        </div>
                    </div>

                    <div v-else class="p-8 text-center text-xs text-slate-400">
                        Belum ada video potensi daerah yang ditambahkan.
                    </div>
                </div>
            </section>

            <!-- 3. KATALOG POTENSI UNGGULAN & PELUANG INVESTASI -->
            <section class="max-w-7xl mx-auto px-4 sm:px-8 space-y-6">
                <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-3 border-b border-slate-200 pb-4">
                    <div>
                        <span class="text-xs font-bold uppercase tracking-[0.14em] text-[#006c3a]">
                            Data Potensi Unggulan Daerah
                        </span>
                        <h2 class="text-xl sm:text-2xl font-extrabold text-[#024425] tracking-tight mt-0.5">
                            Komoditas, Destinasi &amp; Peluang Investasi Pringsewu
                        </h2>
                    </div>

                    <div class="flex flex-wrap items-center gap-1.5 text-xs">
                        <button
                            type="button"
                            :class="[
                                activeSector === 'all' ? 'bg-[#024425] text-white' : 'bg-white border border-slate-300 text-slate-700',
                                'px-3 py-1.5 rounded-xs font-bold cursor-pointer',
                            ]"
                            @click="activeSector = 'all'"
                        >
                            Semua ({{ potentials.length }})
                        </button>
                        <button
                            v-for="w in sectorWidgets"
                            :key="`f-${w.key}`"
                            type="button"
                            :class="[
                                activeSector === w.key ? 'bg-[#024425] text-white' : 'bg-white border border-slate-300 text-slate-700',
                                'px-3 py-1.5 rounded-xs font-bold cursor-pointer',
                            ]"
                            @click="activeSector = w.key"
                        >
                            {{ w.title }}
                        </button>
                    </div>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                    <article
                        v-for="item in filteredPotentials"
                        :key="item.id"
                        class="bg-white rounded-md border border-slate-200/90 hover:border-[#006c3a]/55 shadow-2xs hover:shadow-md transition-all duration-200 overflow-hidden flex flex-col justify-between group"
                    >
                        <div>
                            <div class="relative aspect-[16/10] bg-slate-900 overflow-hidden">
                                <img
                                    :src="item.image_path || '/images/hero/hero_way_sekampung.jpg'"
                                    :alt="item.title"
                                    loading="lazy"
                                    class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-700"
                                />
                                <div class="absolute inset-0 bg-gradient-to-t from-slate-950/75 via-slate-950/15 to-transparent" />
                                <div class="absolute top-3 left-3 flex items-center gap-1.5">
                                    <span
                                        class="px-2.5 py-0.5 rounded-xs text-white text-[10px] font-extrabold uppercase tracking-wider"
                                        :style="{ backgroundColor: sectorMeta(item.sector).markerColor }"
                                    >
                                        {{ sectorMeta(item.sector).title }}
                                    </span>
                                </div>
                                <div class="absolute bottom-3 left-3 right-3 flex items-center justify-between text-[11px] font-semibold text-white/90">
                                    <span class="inline-flex items-center gap-1">
                                        <MapPin class="w-3.5 h-3.5 text-emerald-300" />
                                        Kec. {{ item.district_name }}
                                    </span>
                                    <span v-if="item.metric_value" class="px-2 py-0.5 rounded-xs bg-white/15 backdrop-blur-xs text-[10px] font-extrabold">
                                        {{ item.metric_value }}
                                    </span>
                                </div>
                            </div>

                            <div class="p-5 space-y-3">
                                <h3 class="text-base font-extrabold text-slate-900 group-hover:text-[#024425] leading-snug">
                                    {{ item.title }}
                                </h3>
                                <p class="text-xs text-slate-600 leading-relaxed text-justify line-clamp-3">
                                    {{ item.summary }}
                                </p>
                                <div v-if="item.investment_opportunity" class="p-2.5 rounded-sm bg-emerald-50/70 border border-emerald-200/70 text-[11px] text-[#024425]">
                                    <strong class="inline-flex items-center gap-1 text-[#006c3a] uppercase text-[10px] tracking-wider">
                                        <TrendingUp class="w-3 h-3" /> Peluang Investasi:
                                    </strong>
                                    <span class="block mt-0.5 font-medium line-clamp-2">{{ item.investment_opportunity }}</span>
                                </div>
                            </div>
                        </div>

                        <div class="px-5 py-3.5 bg-slate-50/80 border-t border-slate-100 flex items-center justify-between">
                            <span class="text-[11px] font-semibold text-slate-400">
                                {{ item.metric_label || 'Potensi Unggulan' }}
                            </span>
                            <button
                                type="button"
                                class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:text-[#006c3a] cursor-pointer"
                                @click="selectedPotential = item"
                            >
                                <span>Detail Potensi</span>
                                <ArrowRight class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </article>
                </div>
            </section>

            <!-- 4. GALERI FOTO POTENSI DAERAH (LIGHTBOX ZOOM) -->
            <section v-if="photos.length > 0" class="max-w-7xl mx-auto px-4 sm:px-8 space-y-5">
                <div class="flex items-center justify-between border-b border-slate-200 pb-3">
                    <div class="flex items-center gap-2">
                        <ImageIcon class="w-4 h-4 text-[#006c3a]" />
                        <h2 class="text-lg font-extrabold text-[#024425]">
                            Galeri Foto Potensi &amp; Lanskap Pringsewu
                        </h2>
                    </div>
                    <span class="text-[11px] font-semibold text-slate-400">Klik foto untuk perbesar</span>
                </div>

                <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                    <button
                        v-for="ph in photos"
                        :key="ph.id"
                        type="button"
                        class="group relative aspect-[4/3] rounded-md overflow-hidden border border-slate-200 bg-slate-900 text-left cursor-zoom-in shadow-2xs hover:shadow-md transition-all"
                        @click="lightboxPhoto = ph"
                    >
                        <img
                            :src="ph.image_path || '/images/hero/hero_welcome_arch.jpg'"
                            :alt="ph.title"
                            loading="lazy"
                            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                        />
                        <div class="absolute inset-0 bg-gradient-to-t from-slate-950/80 via-transparent to-transparent" />
                        <span class="absolute top-2.5 right-2.5 w-7 h-7 rounded-sm bg-black/45 text-white flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity">
                            <ZoomIn class="w-3.5 h-3.5" />
                        </span>
                        <div class="absolute bottom-2.5 left-3 right-3 text-white">
                            <span class="block text-xs font-bold leading-snug line-clamp-1">{{ ph.title }}</span>
                            <span v-if="ph.caption" class="block text-[10px] text-white/80 line-clamp-1">{{ ph.caption }}</span>
                        </div>
                    </button>
                </div>
            </section>
        </div>

        <!-- MODAL DETAIL POTENSI DAERAH (SPLIT KIRI KONTEN - KANAN GAMBAR + HEADER TAPIS GAJAH) -->
        <Teleport to="body">
            <div
                v-if="selectedPotential"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-4 sm:p-6"
                @click.self="selectedPotential = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-4xl max-h-[88vh] overflow-hidden flex flex-col">
                    <div class="relative px-6 py-6 sm:px-7 sm:py-7 min-h-[120px] bg-[#024425] text-white shrink-0 overflow-hidden flex items-center">
                        <div
                            class="absolute inset-0 bg-cover bg-no-repeat opacity-55 pointer-events-none"
                            style="background-image: url('/images/backgrounds/modal_header_tapis_gajah.jpg'); background-position: center 38%;"
                            aria-hidden="true"
                        />
                        <div
                            class="absolute inset-0 bg-gradient-to-r from-[#024425]/80 via-[#024425]/45 to-[#024425]/25 pointer-events-none"
                            aria-hidden="true"
                        />
                        <div class="relative z-10 w-full flex items-start justify-between gap-4">
                            <div class="space-y-1 max-w-xl">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/15 border border-white/15 text-[10px] font-extrabold uppercase tracking-wider text-emerald-200">
                                    {{ sectorMeta(selectedPotential.sector).title }} • Kec. {{ selectedPotential.district_name }}
                                </span>
                                <h3 class="text-base sm:text-xl font-extrabold leading-snug">
                                    {{ selectedPotential.title }}
                                </h3>
                            </div>
                            <button
                                type="button"
                                class="p-1.5 rounded-sm bg-black/25 hover:bg-black/45 border border-white/15 text-white cursor-pointer shrink-0"
                                @click="selectedPotential = null"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-6 sm:p-7 overflow-y-auto flex-1">
                        <div class="grid grid-cols-1 md:grid-cols-12 gap-6 items-start">
                            <div class="md:col-span-7 space-y-4">
                                <p class="text-xs sm:text-sm font-semibold text-slate-800 border-l-3 border-[#006c3a] pl-3.5 leading-relaxed text-justify">
                                    {{ selectedPotential.summary }}
                                </p>
                                <p class="text-xs sm:text-sm text-slate-600 leading-[1.85] text-justify whitespace-pre-line">
                                    {{ selectedPotential.details }}
                                </p>
                                <div v-if="selectedPotential.investment_opportunity" class="p-3.5 rounded-sm bg-emerald-50/75 border border-emerald-200/80 space-y-1">
                                    <span class="flex items-center gap-1 text-[10px] font-extrabold uppercase text-[#006c3a]">
                                        <TrendingUp class="w-3.5 h-3.5" /> Peluang Investasi &amp; Pengembangan
                                    </span>
                                    <p class="text-xs font-bold text-[#024425] leading-relaxed">
                                        {{ selectedPotential.investment_opportunity }}
                                    </p>
                                </div>
                            </div>

                            <div class="md:col-span-5 space-y-3">
                                <div class="rounded-md overflow-hidden border border-slate-200 bg-slate-100 shadow-xs">
                                    <img
                                        :src="selectedPotential.image_path || '/images/hero/hero_way_sekampung.jpg'"
                                        :alt="selectedPotential.title"
                                        class="w-full aspect-[4/3] object-cover block"
                                    />
                                </div>
                                <div v-if="selectedPotential.metric_value" class="p-3.5 rounded-md bg-slate-50 border border-slate-200/80">
                                    <span class="block text-[10px] font-bold uppercase text-slate-400">
                                        {{ selectedPotential.metric_label || 'Indikator Utama' }}
                                    </span>
                                    <span class="block text-base font-extrabold text-[#024425] mt-0.5">
                                        {{ selectedPotential.metric_value }}
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200/80 flex items-center justify-between shrink-0">
                        <span class="text-[11px] font-semibold text-slate-400">BAPPERIDA Kabupaten Pringsewu</span>
                        <button
                            type="button"
                            class="px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="selectedPotential = null"
                        >
                            Tutup
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>

        <!-- LIGHTBOX GALERI FOTO -->
        <Teleport to="body">
            <div
                v-if="lightboxPhoto"
                class="fixed inset-0 z-[110] bg-slate-950/90 backdrop-blur-sm flex flex-col items-center justify-center p-4 sm:p-8"
                @click.self="lightboxPhoto = null"
            >
                <button
                    type="button"
                    class="fixed top-5 right-5 w-10 h-10 rounded-md bg-white/15 hover:bg-white/25 text-white flex items-center justify-center cursor-pointer"
                    @click="lightboxPhoto = null"
                >
                    <X class="w-5 h-5" />
                </button>
                <img
                    :src="lightboxPhoto.image_path || ''"
                    :alt="lightboxPhoto.title"
                    class="max-h-[78vh] max-w-5xl w-auto object-contain rounded-md shadow-2xl"
                />
                <div class="mt-3 text-center text-white max-w-xl">
                    <p class="text-sm font-bold">{{ lightboxPhoto.title }}</p>
                    <p v-if="lightboxPhoto.caption" class="text-xs text-emerald-100/85 mt-0.5">{{ lightboxPhoto.caption }}</p>
                </div>
            </div>
        </Teleport>
    </PublicLayout>
</template>

<style scoped>
:deep(.osm-clean-tiles) {
    filter: grayscale(78%) brightness(1.06) contrast(0.92);
}

:deep(.bapperida-pot-tooltip) {
    font-family: 'Plus Jakarta Sans', sans-serif;
    font-size: 11px;
    font-weight: 700;
    color: #024425;
    border-radius: 4px;
    border: 1px solid #cbd5e1;
    padding: 4px 8px;
}
</style>
