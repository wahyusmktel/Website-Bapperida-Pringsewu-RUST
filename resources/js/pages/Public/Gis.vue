<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Home,
    ChevronRight,
    Map as MapIcon,
    Layers,
    MapPin,
    Search,
    RotateCcw,
    Download,
    Users,
    Maximize2,
    Building2,
    Navigation,
    Eye,
    EyeOff,
    ArrowRight,
    Calendar,
    Compass,
    X,
} from 'lucide-vue-next';

interface GisDistrictItem {
    id: string;
    name: string;
    population: number;
    area_km2: number;
    villages_count: number;
    poverty_rate: number;
    road_good_percent: number;
    stunting_rate: number;
    featured_potential: string;
    data_year: number;
}

interface GisPointItem {
    id: string;
    name: string;
    category: 'pemerintahan' | 'infrastruktur' | 'ekonomi' | 'kesehatan' | 'wisata' | string;
    district_name: string;
    latitude: number;
    longitude: number;
    address: string;
    description: string | null;
}

interface GisNewsItem {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    featured_image: string | null;
    published_at: string;
}

interface Props {
    districts: GisDistrictItem[];
    points: GisPointItem[];
    gisNews: GisNewsItem[];
}

const props = defineProps<Props>();

type ThematicMode = 'administrasi' | 'kepadatan' | 'kemiskinan' | 'infrastruktur' | 'stunting';
type BasemapMode = 'clean' | 'osm' | 'satellite';

const thematicMode = ref<ThematicMode>('administrasi');
const basemapMode = ref<BasemapMode>('clean');
const showPointsLayer = ref(true);
const activePointCategory = ref<string>('all');
const searchQuery = ref('');
const selectedDistrict = ref<GisDistrictItem | null>(props.districts[0] ?? null);
const mapLoading = ref(true);

const mapContainerRef = ref<HTMLDivElement | null>(null);
let map: L.Map | null = null;
let currentTileLayer: L.TileLayer | null = null;
let districtGeoLayer: L.GeoJSON | null = null;
let regencyBorderLayer: L.GeoJSON | null = null;
let pointsLayerGroup: L.LayerGroup | null = null;
const districtLayersByName = new Map<string, L.Layer>();

const normalizeDistrictKey = (name?: string | null) =>
    (name ?? '').toLowerCase().replace(/\s+/g, '').trim();

const districtMap = computed(() => {
    const m = new Map<string, GisDistrictItem>();
    for (const d of props.districts) {
        m.set(normalizeDistrictKey(d.name), d);
    }
    return m;
});

const totalStats = computed(() => {
    const population = props.districts.reduce((acc, d) => acc + d.population, 0);
    const area = props.districts.reduce((acc, d) => acc + d.area_km2, 0);
    const villages = props.districts.reduce((acc, d) => acc + d.villages_count, 0);
    return {
        districts: props.districts.length,
        population,
        area: area.toFixed(2).replace('.', ','),
        villages,
    };
});

const findDistrict = (name?: string | null): GisDistrictItem | undefined => {
    if (!name) return undefined;
    return districtMap.value.get(normalizeDistrictKey(name));
};

const getDensity = (d: GisDistrictItem): number => {
    if (!d.area_km2 || d.area_km2 <= 0) return 0;
    return Math.round(d.population / d.area_km2);
};

// Thematic Choropleth Colors
const adminPalette = [
    '#024425',
    '#006c3a',
    '#0f766e',
    '#15803d',
    '#047857',
    '#065f46',
    '#0d9488',
    '#166534',
    '#115e59',
];

const getFeatureFillColor = (name?: string): string => {
    const d = findDistrict(name);
    if (!d) return '#94a3b8';

    if (thematicMode.value === 'administrasi') {
        const idx = props.districts.findIndex((item) => item.id === d.id);
        return adminPalette[(idx >= 0 ? idx : 0) % adminPalette.length];
    }

    if (thematicMode.value === 'kepadatan') {
        const dens = getDensity(d);
        if (dens >= 1200) return '#024425';
        if (dens >= 800) return '#006c3a';
        if (dens >= 500) return '#10b981';
        return '#6ee7b7';
    }

    if (thematicMode.value === 'kemiskinan') {
        if (d.poverty_rate >= 10.5) return '#b91c1c';
        if (d.poverty_rate >= 9.2) return '#ea580c';
        if (d.poverty_rate >= 8.2) return '#f59e0b';
        return '#10b981';
    }

    if (thematicMode.value === 'infrastruktur') {
        if (d.road_good_percent >= 86) return '#024425';
        if (d.road_good_percent >= 82) return '#006c3a';
        if (d.road_good_percent >= 78) return '#10b981';
        return '#f59e0b';
    }

    // stunting
    if (d.stunting_rate >= 15.0) return '#b91c1c';
    if (d.stunting_rate >= 13.8) return '#ea580c';
    if (d.stunting_rate >= 12.8) return '#f59e0b';
    return '#006c3a';
};

const legendItems = computed(() => {
    switch (thematicMode.value) {
        case 'kepadatan':
            return [
                { color: '#024425', label: 'Sangat Padat (>= 1.200 jiwa/km²)' },
                { color: '#006c3a', label: 'Padat (800 – 1.199 jiwa/km²)' },
                { color: '#10b981', label: 'Sedang (500 – 799 jiwa/km²)' },
                { color: '#6ee7b7', label: 'Rendah (< 500 jiwa/km²)' },
            ];
        case 'kemiskinan':
            return [
                { color: '#b91c1c', label: 'Prioritas Tinggi (>= 10,5%)' },
                { color: '#ea580c', label: 'Sedang-Tinggi (9,2% – 10,4%)' },
                { color: '#f59e0b', label: 'Moderat (8,2% – 9,1%)' },
                { color: '#10b981', label: 'Relatif Rendah (< 8,2%)' },
            ];
        case 'infrastruktur':
            return [
                { color: '#024425', label: 'Sangat Mantap (>= 86%)' },
                { color: '#006c3a', label: 'Mantap (82% – 85,9%)' },
                { color: '#10b981', label: 'Cukup Baik (78% – 81,9%)' },
                { color: '#f59e0b', label: 'Perlu Peningkatan (< 78%)' },
            ];
        case 'stunting':
            return [
                { color: '#b91c1c', label: 'Fokus Konvergensi (>= 15%)' },
                { color: '#ea580c', label: 'Waspada (13,8% – 14,9%)' },
                { color: '#f59e0b', label: 'Moderat (12,8% – 13,7%)' },
                { color: '#006c3a', label: 'Terkendali (< 12,8%)' },
            ];
        default:
            return [
                { color: '#024425', label: 'Wilayah Administrasi 9 Kecamatan' },
                { color: '#0f172a', label: 'Garis Batas Kabupaten Pringsewu' },
            ];
    }
});

const categoryMeta: Record<string, { label: string; color: string }> = {
    pemerintahan: { label: 'Pemerintahan', color: '#024425' },
    infrastruktur: { label: 'Infrastruktur', color: '#0f766e' },
    kesehatan: { label: 'Kesehatan', color: '#dc2626' },
    pertanian: { label: 'Pertanian & Pangan', color: '#006c3a' },
    perikanan: { label: 'Perikanan Air Tawar', color: '#0284c7' },
    umkm: { label: 'UMKM & Ekonomi Kreatif', color: '#d97706' },
    pariwisata: { label: 'Pariwisata & Ikon Daerah', color: '#2563eb' },
};

const filteredPoints = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.points.filter((p) => {
        const matchCat = activePointCategory.value === 'all' || p.category === activePointCategory.value;
        const matchQ =
            !q ||
            p.name.toLowerCase().includes(q) ||
            p.district_name.toLowerCase().includes(q) ||
            p.address.toLowerCase().includes(q);
        return matchCat && matchQ;
    });
});

const matchingDistricts = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return [];
    return props.districts.filter(
        (d) => d.name.toLowerCase().includes(q) || d.featured_potential.toLowerCase().includes(q)
    );
});

const setBasemap = (mode: BasemapMode) => {
    basemapMode.value = mode;
    if (!map) return;
    if (currentTileLayer) {
        map.removeLayer(currentTileLayer);
    }

    if (mode === 'satellite') {
        currentTileLayer = L.tileLayer(
            'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}',
            {
                attribution: '&copy; Esri, Maxar, Earthstar Geographics',
                maxZoom: 18,
            }
        );
    } else if (mode === 'osm') {
        currentTileLayer = L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
            attribution: '&copy; OpenStreetMap contributors',
            maxZoom: 19,
        });
    } else {
        // Peta Bersih berbasis OpenStreetMap (100% gratis tanpa API key) dengan filter halus
        currentTileLayer = L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
            attribution: '&copy; OpenStreetMap contributors',
            maxZoom: 19,
            className: 'osm-clean-tiles',
        });
    }

    currentTileLayer.addTo(map);
};

const restyleDistrictPolygons = () => {
    if (!districtGeoLayer) return;
    districtGeoLayer.setStyle((feature) => {
        const name = (feature?.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan;
        const isSelected =
            selectedDistrict.value &&
            name &&
            name.toLowerCase().trim() === selectedDistrict.value.name.toLowerCase().trim();
        return {
            fillColor: getFeatureFillColor(name),
            weight: isSelected ? 3 : 1.5,
            color: isSelected ? '#0f172a' : '#ffffff',
            fillOpacity: isSelected ? 0.82 : 0.65,
        };
    });
};

const renderPointMarkers = () => {
    if (!map || !pointsLayerGroup) return;
    pointsLayerGroup.clearLayers();
    if (!showPointsLayer.value) return;

    for (const pt of filteredPoints.value) {
        const meta = categoryMeta[pt.category] ?? { label: pt.category, color: '#024425' };
        const icon = L.divIcon({
            className: 'bapperida-gis-marker',
            html: `<div style="width:16px;height:16px;border-radius:9999px;background:${meta.color};border:2.5px solid #ffffff;box-shadow:0 2px 6px rgba(15,23,42,0.4);"></div>`,
            iconSize: [16, 16],
            iconAnchor: [8, 8],
        });

        const safeName = pt.name.replace(/</g, '&lt;');
        const safeAddr = pt.address.replace(/</g, '&lt;');
        const safeDesc = (pt.description || '').replace(/</g, '&lt;');
        const mapsLink = `https://www.google.com/maps?q=${pt.latitude},${pt.longitude}`;

        const popupHtml = `
            <div style="font-family:'Plus Jakarta Sans',sans-serif;min-width:210px;max-width:260px;">
                <span style="display:inline-block;font-size:10px;font-weight:800;text-transform:uppercase;color:${meta.color};margin-bottom:3px;">${meta.label} • Kec. ${pt.district_name}</span>
                <div style="font-size:13px;font-weight:800;color:#0f172a;line-height:1.3;margin-bottom:4px;">${safeName}</div>
                ${safeAddr ? `<div style="font-size:11px;color:#475569;margin-bottom:6px;">${safeAddr}</div>` : ''}
                ${safeDesc ? `<div style="font-size:11px;color:#334155;line-height:1.45;margin-bottom:8px;">${safeDesc}</div>` : ''}
                <a href="${mapsLink}" target="_blank" rel="noopener noreferrer" style="display:inline-block;font-size:11px;font-weight:700;color:#024425;text-decoration:underline;">Buka di Google Maps →</a>
            </div>
        `;

        L.marker([pt.latitude, pt.longitude], { icon })
            .bindPopup(popupHtml)
            .addTo(pointsLayerGroup);
    }
};

const focusDistrict = (d: GisDistrictItem) => {
    selectedDistrict.value = d;
    restyleDistrictPolygons();
    const layer = districtLayersByName.get(d.name.toLowerCase().trim());
    if (map && layer && 'getBounds' in layer && typeof (layer as L.Polygon).getBounds === 'function') {
        map.fitBounds((layer as L.Polygon).getBounds(), { padding: [36, 36], maxZoom: 13 });
    }
};

const focusPoint = (pt: GisPointItem) => {
    if (!map) return;
    showPointsLayer.value = true;
    map.flyTo([pt.latitude, pt.longitude], 14, { duration: 0.7 });
    const d = findDistrict(pt.district_name);
    if (d) selectedDistrict.value = d;
};

const resetMapView = () => {
    if (!map) return;
    if (regencyBorderLayer) {
        map.fitBounds(regencyBorderLayer.getBounds(), { padding: [20, 20] });
    } else {
        map.setView([-5.358, 104.975], 11);
    }
};

const formatDate = (raw: string): string => {
    try {
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'long',
            year: 'numeric',
        }).format(new Date(raw));
    } catch {
        return raw;
    }
};

onMounted(async () => {
    if (!mapContainerRef.value) return;

    map = L.map(mapContainerRef.value, {
        center: [-5.358, 104.975],
        zoom: 11,
        zoomControl: true,
    });

    setBasemap('clean');
    pointsLayerGroup = L.layerGroup().addTo(map);

    try {
        const [kecRes, kabRes] = await Promise.all([
            fetch('/geojson/kecamatan.geojson'),
            fetch('/geojson/kabupaten.geojson'),
        ]);

        if (kecRes.ok) {
            const kecData = await kecRes.json();
            districtGeoLayer = L.geoJSON(kecData, {
                style: (feature) => {
                    const name = (feature?.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan;
                    return {
                        fillColor: getFeatureFillColor(name),
                        weight: 1.5,
                        color: '#ffffff',
                        fillOpacity: 0.65,
                    };
                },
                onEachFeature: (feature, layer) => {
                    const name = (feature.properties as { nm_kecamatan?: string } | undefined)?.nm_kecamatan || '';
                    if (name) {
                        districtLayersByName.set(name.toLowerCase().trim(), layer);
                        layer.bindTooltip(`Kecamatan ${name}`, {
                            sticky: true,
                            direction: 'top',
                            className: 'bapperida-gis-tooltip',
                        });
                    }

                    layer.on({
                        mouseover: (e) => {
                            const target = e.target as L.Path;
                            target.setStyle({ weight: 3, color: '#024425', fillOpacity: 0.85 });
                        },
                        mouseout: () => {
                            restyleDistrictPolygons();
                        },
                        click: (e) => {
                            const matched = findDistrict(name);
                            if (matched) {
                                selectedDistrict.value = matched;
                            }
                            restyleDistrictPolygons();
                            if (map && 'getBounds' in e.target) {
                                map.fitBounds(e.target.getBounds(), { padding: [36, 36], maxZoom: 13 });
                            }
                        },
                    });
                },
            }).addTo(map);
        }

        if (kabRes.ok) {
            const kabData = await kabRes.json();
            regencyBorderLayer = L.geoJSON(kabData, {
                style: {
                    color: '#0f172a',
                    weight: 2.5,
                    fillOpacity: 0,
                    dashArray: '4 3',
                },
                interactive: false,
            }).addTo(map);
            map.fitBounds(regencyBorderLayer.getBounds(), { padding: [18, 18] });
        }
    } catch {
        // fallback center view already active
    } finally {
        mapLoading.value = false;
        renderPointMarkers();
    }
});

onUnmounted(() => {
    if (map) {
        map.remove();
        map = null;
    }
});

watch(thematicMode, () => {
    restyleDistrictPolygons();
});

watch([showPointsLayer, activePointCategory, searchQuery], () => {
    renderPointMarkers();
});
</script>

<template>
    <Head>
        <title>Sistem Informasi Geografis (GIS) - BAPPERIDA Kabupaten Pringsewu</title>
        <meta
            name="description"
            content="Portal WebGIS interaktif Kabupaten Pringsewu: peta tematik 9 kecamatan, batas wilayah GeoJSON resmi, kepadatan penduduk, kemiskinan, infrastruktur, dan titik strategis daerah."
        />
        <meta property="og:title" content="Sistem Informasi Geografis (GIS) - BAPPERIDA Kabupaten Pringsewu" />
        <meta
            property="og:description"
            content="Pemetaan digital dan analisis geospasial 9 kecamatan Kabupaten Pringsewu untuk perencanaan pembangunan berbasis data."
        />
    </Head>

    <PublicLayout title="Sistem Informasi Geografis (GIS)">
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
                        Sistem Informasi Geografis (GIS)
                    </span>
                </nav>
            </div>
        </div>

        <!-- Header Banner with Quick Regional Spatial Counters -->
        <section class="relative overflow-hidden bg-gradient-to-b from-white via-[#F8FAFC] to-[#F8FAFC] border-b border-slate-200/80 py-9 sm:py-11">
            <div
                class="absolute inset-0 bg-cover bg-bottom bg-no-repeat opacity-20 pointer-events-none"
                style="background-image: url('/images/backgrounds/tapis_warta_bg.jpg');"
                aria-hidden="true"
            />
            <div class="relative z-10 max-w-7xl mx-auto px-4 sm:px-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
                <div class="space-y-2 max-w-2xl">
                    <span class="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.16em] text-[#006c3a]">
                        <Compass class="w-3.5 h-3.5" />
                        <span>Pemetaan Digital &amp; Geospasial Daerah</span>
                    </span>
                    <h1 class="text-2xl sm:text-3xl font-extrabold text-[#024425] tracking-tight leading-tight">
                        Sistem Informasi Geografis (WebGIS) Kabupaten Pringsewu
                    </h1>
                    <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                        Eksplorasi peta tematik 9 kecamatan, batas administrasi GeoJSON resmi, persebaran fasilitas strategis, dan data spasial untuk mendukung perencanaan pembangunan Kabupaten Pringsewu.
                    </p>
                </div>

                <!-- Spatial Quick Stats -->
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 shrink-0">
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Kecamatan</span>
                        <span class="block text-base sm:text-lg font-extrabold text-[#024425] tabular-nums">{{ totalStats.districts }}</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Pekon / Kel</span>
                        <span class="block text-base sm:text-lg font-extrabold text-[#024425] tabular-nums">{{ totalStats.villages }}</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Luas Wilayah</span>
                        <span class="block text-base sm:text-lg font-extrabold text-[#006c3a] tabular-nums">{{ totalStats.area }} km²</span>
                    </div>
                    <div class="bg-white/95 rounded-md border border-slate-200/90 px-3.5 py-2.5 shadow-2xs">
                        <span class="block text-[10px] font-bold uppercase text-slate-400">Titik Strategis</span>
                        <span class="block text-base sm:text-lg font-extrabold text-[#006c3a] tabular-nums">{{ points.length }} Lokasi</span>
                    </div>
                </div>
            </div>
        </section>

        <!-- INTERACTIVE WEBGIS WORKSPACE -->
        <section class="bg-[#F8FAFC] py-8 sm:py-10">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 space-y-6">
                <!-- Map Control Toolbar -->
                <div class="bg-white rounded-md border border-slate-200/90 p-3.5 sm:p-4 shadow-2xs flex flex-col lg:flex-row lg:items-center justify-between gap-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <!-- Thematic Selector -->
                        <div class="inline-flex items-center gap-1.5">
                            <Layers class="w-4 h-4 text-[#006c3a] shrink-0" />
                            <select
                                v-model="thematicMode"
                                aria-label="Pilih Peta Tematik"
                                class="px-3 py-1.5 rounded-sm border border-slate-300 bg-white text-xs font-bold text-[#024425] focus:border-[#006c3a] outline-none cursor-pointer"
                            >
                                <option value="administrasi">Peta Tematik: Batas Administrasi</option>
                                <option value="kepadatan">Peta Tematik: Kepadatan Penduduk</option>
                                <option value="kemiskinan">Peta Tematik: Tingkat Kemiskinan (%)</option>
                                <option value="infrastruktur">Peta Tematik: Jalan Mantap (%)</option>
                                <option value="stunting">Peta Tematik: Prevalensi Stunting (%)</option>
                            </select>
                        </div>

                        <!-- Basemap Switcher -->
                        <div class="inline-flex items-center bg-slate-100 p-0.5 rounded-sm text-[11px] font-bold">
                            <button
                                type="button"
                                :class="[
                                    basemapMode === 'clean' ? 'bg-[#024425] text-white' : 'text-slate-600 hover:text-slate-900',
                                    'px-2.5 py-1 rounded-xs transition-colors cursor-pointer',
                                ]"
                                @click="setBasemap('clean')"
                            >
                                Peta Bersih
                            </button>
                            <button
                                type="button"
                                :class="[
                                    basemapMode === 'osm' ? 'bg-[#024425] text-white' : 'text-slate-600 hover:text-slate-900',
                                    'px-2.5 py-1 rounded-xs transition-colors cursor-pointer',
                                ]"
                                @click="setBasemap('osm')"
                            >
                                Jalan (OSM)
                            </button>
                            <button
                                type="button"
                                :class="[
                                    basemapMode === 'satellite' ? 'bg-[#024425] text-white' : 'text-slate-600 hover:text-slate-900',
                                    'px-2.5 py-1 rounded-xs transition-colors cursor-pointer',
                                ]"
                                @click="setBasemap('satellite')"
                            >
                                Satelit
                            </button>
                        </div>

                        <!-- Toggle Points Layer -->
                        <button
                            type="button"
                            :class="[
                                showPointsLayer
                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                    : 'bg-white text-slate-500 border-slate-200',
                                'inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm border text-xs font-bold cursor-pointer',
                            ]"
                            @click="showPointsLayer = !showPointsLayer"
                        >
                            <Eye v-if="showPointsLayer" class="w-3.5 h-3.5 text-[#006c3a]" />
                            <EyeOff v-else class="w-3.5 h-3.5" />
                            <span>Titik Lokasi</span>
                        </button>
                    </div>

                    <div class="flex flex-wrap items-center gap-2">
                        <!-- Search Location -->
                        <div class="relative flex-1 sm:w-64">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Cari kecamatan atau lokasi..."
                                class="w-full pl-9 pr-8 py-1.5 rounded-sm border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                            <button
                                v-if="searchQuery"
                                type="button"
                                class="absolute right-2.5 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-700 cursor-pointer"
                                @click="searchQuery = ''"
                            >
                                <X class="w-3.5 h-3.5" />
                            </button>

                            <!-- Quick Search Dropdown -->
                            <div
                                v-if="searchQuery.trim().length > 0 && (matchingDistricts.length > 0 || filteredPoints.length > 0)"
                                class="absolute left-0 right-0 top-full mt-1 bg-white rounded-md border border-slate-200 shadow-xl z-[1000] max-h-60 overflow-y-auto divide-y divide-slate-100"
                            >
                                <button
                                    v-for="d in matchingDistricts"
                                    :key="`sr-d-${d.id}`"
                                    type="button"
                                    class="w-full px-3 py-2 text-left hover:bg-emerald-50 text-xs flex items-center justify-between cursor-pointer"
                                    @click="
                                        focusDistrict(d);
                                        searchQuery = '';
                                    "
                                >
                                    <span class="font-bold text-[#024425]">Kecamatan {{ d.name }}</span>
                                    <span class="text-[10px] text-slate-400">Wilayah</span>
                                </button>
                                <button
                                    v-for="pt in filteredPoints.slice(0, 6)"
                                    :key="`sr-p-${pt.id}`"
                                    type="button"
                                    class="w-full px-3 py-2 text-left hover:bg-emerald-50 text-xs flex items-center justify-between gap-2 cursor-pointer"
                                    @click="
                                        focusPoint(pt);
                                        searchQuery = '';
                                    "
                                >
                                    <span class="font-semibold text-slate-800 truncate">{{ pt.name }}</span>
                                    <span class="text-[10px] text-[#006c3a] shrink-0">{{ pt.district_name }}</span>
                                </button>
                            </div>
                        </div>

                        <button
                            type="button"
                            title="Reset Tampilan Peta Pringsewu"
                            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm border border-slate-300 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700 cursor-pointer"
                            @click="resetMapView"
                        >
                            <RotateCcw class="w-3.5 h-3.5 text-[#006c3a]" />
                            <span class="hidden sm:inline">Reset Peta</span>
                        </button>
                    </div>
                </div>

                <!-- Main Map + Interactive Side Panel -->
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-stretch">
                    <!-- MAP CANVAS (8 cols) -->
                    <div class="lg:col-span-8 bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden flex flex-col">
                        <div class="relative h-[460px] sm:h-[540px] w-full bg-slate-100">
                            <div ref="mapContainerRef" class="w-full h-full z-10" />

                            <!-- Loading Indicator -->
                            <div
                                v-if="mapLoading"
                                class="absolute inset-0 z-20 bg-white/80 backdrop-blur-xs flex items-center justify-center text-xs font-bold text-[#024425]"
                            >
                                Memuat poligon GeoJSON Kabupaten Pringsewu...
                            </div>

                            <!-- Floating Legend Box (Bottom Left) -->
                            <div class="absolute bottom-3 left-3 z-[400] bg-white/95 backdrop-blur-xs rounded-md border border-slate-200/90 shadow-md px-3.5 py-2.5 max-w-[240px]">
                                <span class="block text-[10px] font-extrabold uppercase tracking-wider text-[#024425] mb-1.5">
                                    Legenda Peta Tematik
                                </span>
                                <ul class="space-y-1">
                                    <li
                                        v-for="(leg, idx) in legendItems"
                                        :key="idx"
                                        class="flex items-center gap-2 text-[10px] font-semibold text-slate-700"
                                    >
                                        <span
                                            class="w-3 h-3 rounded-xs shrink-0 border border-black/10"
                                            :style="{ backgroundColor: leg.color }"
                                        />
                                        <span>{{ leg.label }}</span>
                                    </li>
                                </ul>
                            </div>
                        </div>

                        <!-- Bottom Download GeoJSON Bar -->
                        <div class="px-4 py-3 bg-slate-50 border-t border-slate-200/80 flex flex-wrap items-center justify-between gap-2 text-xs">
                            <span class="text-slate-500 font-medium">
                                Data batas wilayah resmi format terbuka GeoJSON (WGS 84)
                            </span>
                            <div class="flex items-center gap-2">
                                <a
                                    href="/geojson/kecamatan.geojson"
                                    download="pringsewu-kecamatan.geojson"
                                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xs bg-white hover:bg-emerald-50 border border-slate-300 text-[11px] font-bold text-[#024425]"
                                >
                                    <Download class="w-3 h-3 text-[#006c3a]" />
                                    <span>GeoJSON Kecamatan</span>
                                </a>
                                <a
                                    href="/geojson/kabupaten.geojson"
                                    download="pringsewu-kabupaten.geojson"
                                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xs bg-white hover:bg-emerald-50 border border-slate-300 text-[11px] font-bold text-[#024425]"
                                >
                                    <Download class="w-3 h-3 text-[#006c3a]" />
                                    <span>GeoJSON Kabupaten</span>
                                </a>
                            </div>
                        </div>
                    </div>

                    <!-- RIGHT INSPECTOR PANEL (4 cols) -->
                    <aside class="lg:col-span-4 space-y-4 flex flex-col">
                        <!-- District Inspector Card -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-sm overflow-hidden">
                            <div class="px-5 py-3.5 bg-[#024425] text-white flex items-center justify-between">
                                <div class="flex items-center gap-2">
                                    <MapIcon class="w-4 h-4 text-emerald-300" />
                                    <h2 class="text-xs font-extrabold uppercase tracking-wider">
                                        Informasi Wilayah Kecamatan
                                    </h2>
                                </div>
                                <span v-if="selectedDistrict" class="text-[10px] font-bold px-2 py-0.5 rounded-xs bg-white/15 text-emerald-200">
                                    {{ selectedDistrict.data_year }}
                                </span>
                            </div>

                            <div v-if="selectedDistrict" class="p-5 space-y-4">
                                <div>
                                    <span class="text-[10px] font-bold uppercase tracking-wider text-[#006c3a]">
                                        Kecamatan Terpilih
                                    </span>
                                    <h3 class="text-xl font-extrabold text-slate-900">
                                        Kecamatan {{ selectedDistrict.name }}
                                    </h3>
                                </div>

                                <div class="grid grid-cols-2 gap-2.5">
                                    <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                        <span class="flex items-center gap-1 text-[10px] font-bold text-slate-400 uppercase">
                                            <Users class="w-3 h-3 text-[#006c3a]" /> Penduduk
                                        </span>
                                        <span class="block text-sm font-extrabold text-[#024425] mt-0.5 tabular-nums">
                                            {{ selectedDistrict.population.toLocaleString('id-ID') }} Jiwa
                                        </span>
                                    </div>
                                    <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                        <span class="flex items-center gap-1 text-[10px] font-bold text-slate-400 uppercase">
                                            <Maximize2 class="w-3 h-3 text-[#006c3a]" /> Luas Wilayah
                                        </span>
                                        <span class="block text-sm font-extrabold text-[#024425] mt-0.5 tabular-nums">
                                            {{ selectedDistrict.area_km2.toFixed(2).replace('.', ',') }} km²
                                        </span>
                                    </div>
                                    <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                        <span class="flex items-center gap-1 text-[10px] font-bold text-slate-400 uppercase">
                                            <Building2 class="w-3 h-3 text-[#006c3a]" /> Pekon / Kel
                                        </span>
                                        <span class="block text-sm font-extrabold text-[#024425] mt-0.5 tabular-nums">
                                            {{ selectedDistrict.villages_count }} Wilayah
                                        </span>
                                    </div>
                                    <div class="p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                                        <span class="block text-[10px] font-bold text-slate-400 uppercase">
                                            Kepadatan
                                        </span>
                                        <span class="block text-sm font-extrabold text-[#006c3a] mt-0.5 tabular-nums">
                                            {{ getDensity(selectedDistrict).toLocaleString('id-ID') }} /km²
                                        </span>
                                    </div>
                                </div>

                                <!-- Thematic Metrics Bars -->
                                <div class="space-y-2.5 pt-2 border-t border-slate-100 text-xs">
                                    <div class="flex items-center justify-between">
                                        <span class="text-slate-600 font-semibold">Jalan Mantap</span>
                                        <span class="font-extrabold text-[#024425] tabular-nums">{{ selectedDistrict.road_good_percent }}%</span>
                                    </div>
                                    <div class="flex items-center justify-between">
                                        <span class="text-slate-600 font-semibold">Tingkat Kemiskinan</span>
                                        <span class="font-extrabold text-amber-700 tabular-nums">{{ selectedDistrict.poverty_rate }}%</span>
                                    </div>
                                    <div class="flex items-center justify-between">
                                        <span class="text-slate-600 font-semibold">Prevalensi Stunting</span>
                                        <span class="font-extrabold text-slate-800 tabular-nums">{{ selectedDistrict.stunting_rate }}%</span>
                                    </div>
                                </div>

                                <div class="p-3 rounded-sm bg-emerald-50/70 border border-emerald-200/80">
                                    <span class="block text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a] mb-0.5">
                                        Potensi Unggulan Wilayah
                                    </span>
                                    <p class="text-xs font-medium text-[#024425] leading-relaxed">
                                        {{ selectedDistrict.featured_potential }}
                                    </p>
                                </div>
                            </div>
                        </div>

                        <!-- Quick District Switcher List -->
                        <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex-1">
                            <div class="px-4 py-3 border-b border-slate-100 flex items-center justify-between">
                                <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                    Pilih Kecamatan
                                </span>
                                <span class="text-[10px] text-slate-400">Klik untuk zoom</span>
                            </div>
                            <div class="p-2.5 grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-2 gap-1.5">
                                <button
                                    v-for="d in districts"
                                    :key="`btn-${d.id}`"
                                    type="button"
                                    :class="[
                                        selectedDistrict?.id === d.id
                                            ? 'bg-[#024425] text-white border-[#024425]'
                                            : 'bg-slate-50 text-slate-700 border-slate-200 hover:border-[#006c3a] hover:text-[#024425]',
                                        'px-2.5 py-2 rounded-xs border text-[11px] font-bold text-left truncate transition-colors cursor-pointer',
                                    ]"
                                    @click="focusDistrict(d)"
                                >
                                    {{ d.name }}
                                </button>
                            </div>
                        </div>
                    </aside>
                </div>

                <!-- STRATEGIC POINTS DIRECTORY (POI) -->
                <div class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-4 border-b border-slate-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <div>
                            <h2 class="text-sm sm:text-base font-extrabold text-[#024425]">
                                Direktori Titik Strategis &amp; Fasilitas Daerah
                            </h2>
                            <p class="text-[11px] text-slate-500">
                                Klik lokasi untuk memfokuskan kamera peta secara otomatis.
                            </p>
                        </div>

                        <div class="flex flex-wrap items-center gap-1.5 text-[11px]">
                            <button
                                type="button"
                                :class="[
                                    activePointCategory === 'all'
                                        ? 'bg-[#024425] text-white'
                                        : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                    'px-2.5 py-1.5 rounded-xs font-bold cursor-pointer',
                                ]"
                                @click="activePointCategory = 'all'"
                            >
                                Semua ({{ points.length }})
                            </button>
                            <button
                                v-for="(meta, key) in categoryMeta"
                                :key="key"
                                type="button"
                                :class="[
                                    activePointCategory === key
                                        ? 'bg-[#024425] text-white'
                                        : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                    'px-2.5 py-1.5 rounded-xs font-bold cursor-pointer',
                                ]"
                                @click="activePointCategory = key"
                            >
                                {{ meta.label }}
                            </button>
                        </div>
                    </div>

                    <div class="p-5 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5">
                        <button
                            v-for="pt in filteredPoints"
                            :key="pt.id"
                            type="button"
                            class="text-left p-4 rounded-md border border-slate-200/90 hover:border-[#006c3a] bg-slate-50/50 hover:bg-emerald-50/40 transition-all group cursor-pointer flex flex-col justify-between gap-2.5"
                            @click="focusPoint(pt)"
                        >
                            <div class="space-y-1.5">
                                <div class="flex items-center justify-between gap-2">
                                    <span
                                        class="px-2 py-0.5 rounded-xs text-[10px] font-extrabold text-white uppercase"
                                        :style="{ backgroundColor: categoryMeta[pt.category]?.color || '#024425' }"
                                    >
                                        {{ categoryMeta[pt.category]?.label || pt.category }}
                                    </span>
                                    <Navigation class="w-3.5 h-3.5 text-slate-400 group-hover:text-[#006c3a] shrink-0" />
                                </div>
                                <h3 class="text-xs sm:text-[13px] font-extrabold text-slate-900 group-hover:text-[#024425] leading-snug">
                                    {{ pt.name }}
                                </h3>
                                <p class="text-[11px] text-slate-500 line-clamp-2">
                                    {{ pt.address }}
                                </p>
                            </div>
                            <span class="inline-flex items-center gap-1 text-[10px] font-bold text-[#006c3a]">
                                <MapPin class="w-3 h-3" />
                                <span>Kec. {{ pt.district_name }}</span>
                            </span>
                        </button>
                    </div>
                </div>

                <!-- RELATED IPW / SPATIAL NEWS -->
                <div v-if="gisNews.length > 0" class="space-y-4 pt-2">
                    <div class="flex items-center justify-between border-b border-slate-200 pb-3">
                        <div>
                            <h2 class="text-base sm:text-lg font-extrabold text-[#024425]">
                                Warta Tata Ruang &amp; Pengembangan Wilayah (IPW)
                            </h2>
                            <p class="text-xs text-slate-500">
                                Publikasi terbaru terkait infrastruktur, tata ruang, dan pemetaan wilayah Kabupaten Pringsewu.
                            </p>
                        </div>
                        <Link
                            href="/berita/ipw"
                            class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:text-[#006c3a] shrink-0"
                        >
                            <span>Berita IPW Lainnya</span>
                            <ArrowRight class="w-3.5 h-3.5" />
                        </Link>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-3 gap-5">
                        <article
                            v-for="art in gisNews"
                            :key="art.id"
                            class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden flex flex-col group"
                        >
                            <Link :href="`/berita/${art.slug}`" class="block aspect-[16/10] bg-slate-100 overflow-hidden">
                                <img
                                    :src="art.featured_image || '/images/hero/hero_way_sekampung.jpg'"
                                    :alt="art.title"
                                    loading="lazy"
                                    class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-500"
                                />
                            </Link>
                            <div class="p-4 flex-1 flex flex-col justify-between gap-3">
                                <div class="space-y-1.5">
                                    <span class="inline-flex items-center gap-1 text-[11px] text-slate-400">
                                        <Calendar class="w-3 h-3 text-[#006c3a]" />
                                        {{ formatDate(art.published_at) }}
                                    </span>
                                    <h3 class="text-sm font-extrabold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2">
                                        <Link :href="`/berita/${art.slug}`">{{ art.title }}</Link>
                                    </h3>
                                    <p class="text-xs text-slate-600 line-clamp-2 leading-relaxed">
                                        {{ art.excerpt }}
                                    </p>
                                </div>
                                <Link
                                    :href="`/berita/${art.slug}`"
                                    class="inline-flex items-center gap-1 text-xs font-bold text-[#024425] hover:text-[#006c3a]"
                                >
                                    <span>Baca Selengkapnya</span>
                                    <ArrowRight class="w-3.5 h-3.5" />
                                </Link>
                            </div>
                        </article>
                    </div>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>

<style scoped>
:deep(.osm-clean-tiles) {
    filter: grayscale(78%) brightness(1.06) contrast(0.92);
}

:deep(.bapperida-gis-tooltip) {
    font-family: 'Plus Jakarta Sans', sans-serif;
    font-size: 11px;
    font-weight: 700;
    color: #024425;
    border-radius: 4px;
    border: 1px solid #cbd5e1;
    box-shadow: 0 4px 12px rgba(15, 23, 42, 0.12);
    padding: 4px 8px;
}
</style>
