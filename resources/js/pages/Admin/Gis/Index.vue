<script setup lang="ts">
import { nextTick, onUnmounted, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Map as MapIcon,
    MapPin,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
    Crosshair,
    Check,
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
    category: string;
    district_name: string;
    latitude: number;
    longitude: number;
    address: string;
    description: string | null;
    is_active: boolean;
}

interface SyncedPotentialPoint {
    id: string;
    name: string;
    sector: string;
    district_name: string;
    latitude: number;
    longitude: number;
    is_active: boolean;
}

interface Props {
    districts: GisDistrictItem[];
    points: GisPointItem[];
    syncedPotentials?: SyncedPotentialPoint[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Sistem Informasi Geografis (GIS)' },
];

const activeTab = ref<'districts' | 'points'>('districts');

// --- EDIT STATISTIK KECAMATAN ---
const editingDistrict = ref<GisDistrictItem | null>(null);
const districtForm = useForm({
    population: 0,
    area_km2: 0,
    villages_count: 0,
    poverty_rate: 0,
    road_good_percent: 0,
    stunting_rate: 0,
    featured_potential: '',
    data_year: 2025,
});

const startEditDistrict = (d: GisDistrictItem) => {
    editingDistrict.value = d;
    districtForm.population = d.population;
    districtForm.area_km2 = d.area_km2;
    districtForm.villages_count = d.villages_count;
    districtForm.poverty_rate = d.poverty_rate;
    districtForm.road_good_percent = d.road_good_percent;
    districtForm.stunting_rate = d.stunting_rate;
    districtForm.featured_potential = d.featured_potential;
    districtForm.data_year = d.data_year;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const submitDistrict = () => {
    if (!editingDistrict.value || districtForm.processing) return;
    const dname = editingDistrict.value.name;
    districtForm.put(`/admin/gis/kecamatan/${editingDistrict.value.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Kecamatan Diperbarui', `Statistik spasial Kecamatan ${dname} berhasil disimpan.`);
            editingDistrict.value = null;
        },
        onError: () => notify.error('Gagal Menyimpan', 'Periksa kembali input angka kecamatan.'),
    });
};

// --- CRUD TITIK LOKASI STRATEGIS (POI) ---
const editingPointId = ref<string | null>(null);
const togglingId = ref<string | null>(null);

const categoryOptions = [
    { value: 'pemerintahan', label: 'Pemerintahan' },
    { value: 'infrastruktur', label: 'Infrastruktur' },
    { value: 'kesehatan', label: 'Kesehatan' },
    { value: 'pertanian', label: 'Pertanian & Pangan' },
    { value: 'perikanan', label: 'Perikanan Air Tawar' },
    { value: 'umkm', label: 'UMKM & Ekonomi Kreatif' },
    { value: 'pariwisata', label: 'Pariwisata & Ikon Daerah' },
];

const categoryLabel = (cat: string) => {
    const norm = cat === 'wisata' ? 'pariwisata' : cat === 'ekonomi' ? 'umkm' : cat;
    return categoryOptions.find((c) => c.value === norm)?.label ?? cat;
};

const pointForm = useForm({
    name: '',
    category: 'pemerintahan',
    district_name: props.districts[0]?.name ?? 'Pringsewu',
    latitude: -5.3578,
    longitude: 104.9746,
    address: '',
    description: '',
    is_active: true,
});

const startEditPoint = (p: GisPointItem) => {
    editingPointId.value = p.id;
    pointForm.name = p.name;
    pointForm.category =
        p.category === 'wisata' ? 'pariwisata' : p.category === 'ekonomi' ? 'umkm' : p.category;
    pointForm.district_name = p.district_name;
    pointForm.latitude = p.latitude;
    pointForm.longitude = p.longitude;
    pointForm.address = p.address;
    pointForm.description = p.description ?? '';
    pointForm.is_active = p.is_active;
    pointForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditPoint = () => {
    editingPointId.value = null;
    pointForm.reset();
    pointForm.category = 'pemerintahan';
    pointForm.district_name = props.districts[0]?.name ?? 'Pringsewu';
    pointForm.latitude = -5.3578;
    pointForm.longitude = 104.9746;
    pointForm.is_active = true;
    pointForm.clearErrors();
};

const submitPoint = () => {
    if (pointForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingPointId.value ? 'Titik Lokasi Diperbarui' : 'Titik Lokasi Ditambahkan',
                'Koordinat lokasi strategis berhasil disimpan ke MariaDB.'
            );
            cancelEditPoint();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali data titik lokasi.');
        },
    };
    if (editingPointId.value) {
        pointForm.put(`/admin/gis/titik/${editingPointId.value}`, opts);
    } else {
        pointForm.post('/admin/gis/titik', opts);
    }
};

const togglePoint = (p: GisPointItem) => {
    if (togglingId.value) return;
    togglingId.value = p.id;
    router.patch(
        `/admin/gis/titik/${p.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `Titik "${p.name}" diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const deletePoint = async (p: GisPointItem) => {
    const ok = await confirmAction({
        title: 'Hapus Titik Lokasi GIS?',
        text: `Lokasi "${p.name}" akan dihapus dari peta WebGIS publik.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/gis/titik/${p.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Titik Dihapus', 'Lokasi strategis berhasil dihapus.');
            if (editingPointId.value === p.id) cancelEditPoint();
        },
    });
};

// --- INTERACTIVE SATELLITE MAP PICKER FOR LAT/LNG ---
const isPickerOpen = ref(false);
const pickerBasemap = ref<'satellite' | 'osm'>('satellite');
const pickerLat = ref(-5.3578);
const pickerLng = ref(104.9746);
const pickerMapEl = ref<HTMLDivElement | null>(null);
let pickerMap: L.Map | null = null;
let pickerMarker: L.Marker | null = null;
let pickerBaseLayer: L.TileLayer | null = null;
let pickerLabelLayer: L.TileLayer | null = null;

const createPinIcon = () =>
    L.divIcon({
        className: 'bapperida-picker-pin',
        html: `<div style="position:relative;width:28px;height:28px;display:flex;align-items:center;justify-content:center;">
            <span style="position:absolute;inset:0;border-radius:9999px;background:rgba(0,108,58,0.28);animation:ping 1.4s cubic-bezier(0,0,0.2,1) infinite;"></span>
            <span style="width:18px;height:18px;border-radius:9999px;background:#024425;border:3px solid #ffffff;box-shadow:0 3px 10px rgba(0,0,0,0.45);"></span>
        </div>`,
        iconSize: [28, 28],
        iconAnchor: [14, 14],
    });

const applyPickerBasemap = (mode: 'satellite' | 'osm') => {
    pickerBasemap.value = mode;
    if (!pickerMap) return;
    if (pickerBaseLayer) pickerMap.removeLayer(pickerBaseLayer);
    if (pickerLabelLayer) {
        pickerMap.removeLayer(pickerLabelLayer);
        pickerLabelLayer = null;
    }

    if (mode === 'satellite') {
        pickerBaseLayer = L.tileLayer(
            'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}',
            { attribution: '&copy; Esri World Imagery', maxZoom: 19 }
        ).addTo(pickerMap);
        pickerLabelLayer = L.tileLayer(
            'https://server.arcgisonline.com/ArcGIS/rest/services/Reference/World_Boundaries_and_Places/MapServer/tile/{z}/{y}/{x}',
            { maxZoom: 19, opacity: 0.85 }
        ).addTo(pickerMap);
    } else {
        pickerBaseLayer = L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
            attribution: '&copy; OpenStreetMap contributors',
            maxZoom: 19,
        }).addTo(pickerMap);
    }
};

const openMapPicker = async () => {
    pickerLat.value = Number(pointForm.latitude) || -5.3578;
    pickerLng.value = Number(pointForm.longitude) || 104.9746;
    isPickerOpen.value = true;

    await nextTick();
    if (!pickerMapEl.value) return;

    if (pickerMap) {
        pickerMap.remove();
        pickerMap = null;
    }

    pickerMap = L.map(pickerMapEl.value, {
        center: [pickerLat.value, pickerLng.value],
        zoom: 14,
    });

    applyPickerBasemap('satellite');

    // Tampilkan garis batas Kabupaten Pringsewu sebagai referensi
    fetch('/geojson/kabupaten.geojson')
        .then((r) => (r.ok ? r.json() : null))
        .then((data) => {
            if (data && pickerMap) {
                L.geoJSON(data, {
                    style: { color: '#34d399', weight: 2, fillOpacity: 0, dashArray: '5 4' },
                    interactive: false,
                }).addTo(pickerMap);
            }
        })
        .catch(() => {});

    pickerMarker = L.marker([pickerLat.value, pickerLng.value], {
        draggable: true,
        icon: createPinIcon(),
    }).addTo(pickerMap);

    pickerMarker.on('dragend', () => {
        if (!pickerMarker) return;
        const pos = pickerMarker.getLatLng();
        pickerLat.value = Number(pos.lat.toFixed(6));
        pickerLng.value = Number(pos.lng.toFixed(6));
    });

    pickerMap.on('click', (e: L.LeafletMouseEvent) => {
        pickerLat.value = Number(e.latlng.lat.toFixed(6));
        pickerLng.value = Number(e.latlng.lng.toFixed(6));
        pickerMarker?.setLatLng(e.latlng);
    });

    setTimeout(() => {
        pickerMap?.invalidateSize();
    }, 150);
};

const closeMapPicker = () => {
    isPickerOpen.value = false;
    if (pickerMap) {
        pickerMap.remove();
        pickerMap = null;
        pickerMarker = null;
        pickerBaseLayer = null;
        pickerLabelLayer = null;
    }
};

const confirmPickedCoords = () => {
    pointForm.latitude = pickerLat.value;
    pointForm.longitude = pickerLng.value;
    closeMapPicker();
    notify.success(
        'Koordinat Dipilih',
        `Latitude ${pointForm.latitude}, Longitude ${pointForm.longitude} otomatis terisi.`
    );
};

onUnmounted(() => {
    if (pickerMap) {
        pickerMap.remove();
        pickerMap = null;
    }
});
</script>

<template>
    <Head title="Kelola GIS - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Sistem Informasi Geografis (GIS)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Data Spasial WebGIS Pringsewu
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Perbarui statistik peta tematik 9 kecamatan dan kelola titik lokasi strategis (koordinat lat/lng).
                    </p>
                </div>
                <a
                    href="/gis"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <MapIcon class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Buka Peta WebGIS Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'districts'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'districts'"
                >
                    <MapIcon class="w-4 h-4" />
                    <span>Statistik 9 Kecamatan ({{ districts.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'points'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'points'"
                >
                    <MapPin class="w-4 h-4" />
                    <span>Titik Lokasi Strategis ({{ points.length + (syncedPotentials?.length ?? 0) }})</span>
                </button>
            </div>

            <!-- TAB 1: STATISTIK 9 KECAMATAN -->
            <div v-if="activeTab === 'districts'" class="space-y-6">
                <section
                    v-if="editingDistrict"
                    class="bg-white rounded-md border border-emerald-200 shadow-sm p-5 sm:p-6 space-y-4"
                >
                    <div class="flex items-center justify-between pb-3 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425]">
                            Ubah Data Spasial: Kecamatan {{ editingDistrict.name }}
                        </h3>
                        <button
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="editingDistrict = null"
                        >
                            <X class="w-3.5 h-3.5" /> Tutup
                        </button>
                    </div>

                    <form @submit.prevent="submitDistrict" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jumlah Penduduk (Jiwa)</label>
                            <input v-model.number="districtForm.population" type="number" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Luas Wilayah (Km²)</label>
                            <input v-model.number="districtForm.area_km2" type="number" step="0.01" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jumlah Pekon / Kel</label>
                            <input v-model.number="districtForm.villages_count" type="number" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun Data</label>
                            <input v-model.number="districtForm.data_year" type="number" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kemiskinan (%)</label>
                            <input v-model.number="districtForm.poverty_rate" type="number" step="0.01" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jalan Mantap (%)</label>
                            <input v-model.number="districtForm.road_good_percent" type="number" step="0.1" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Stunting (%)</label>
                            <input v-model.number="districtForm.stunting_rate" type="number" step="0.1" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="sm:col-span-2 lg:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Potensi Unggulan Wilayah</label>
                            <input v-model="districtForm.featured_potential" type="text" maxlength="255" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="sm:col-span-2 lg:col-span-4 flex justify-end">
                            <button
                                type="submit"
                                :disabled="districtForm.processing"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="districtForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>Simpan Data Kecamatan</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-x-auto">
                    <table class="w-full text-left border-collapse text-xs">
                        <thead>
                            <tr class="bg-slate-50 border-b border-slate-200 text-[11px] font-extrabold uppercase text-slate-500">
                                <th class="px-5 py-3">Kecamatan</th>
                                <th class="px-4 py-3 text-right">Penduduk</th>
                                <th class="px-4 py-3 text-right">Luas (km²)</th>
                                <th class="px-4 py-3 text-right">Pekon/Kel</th>
                                <th class="px-4 py-3 text-right">Kemiskinan</th>
                                <th class="px-4 py-3 text-right">Jalan Mantap</th>
                                <th class="px-4 py-3 text-right">Stunting</th>
                                <th class="px-5 py-3 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-100">
                            <tr v-for="d in districts" :key="d.id" class="hover:bg-slate-50/80">
                                <td class="px-5 py-3 font-extrabold text-[#024425]">{{ d.name }}</td>
                                <td class="px-4 py-3 text-right tabular-nums font-semibold">{{ d.population.toLocaleString('id-ID') }}</td>
                                <td class="px-4 py-3 text-right tabular-nums">{{ d.area_km2 }}</td>
                                <td class="px-4 py-3 text-right tabular-nums">{{ d.villages_count }}</td>
                                <td class="px-4 py-3 text-right tabular-nums">{{ d.poverty_rate }}%</td>
                                <td class="px-4 py-3 text-right tabular-nums font-bold text-[#006c3a]">{{ d.road_good_percent }}%</td>
                                <td class="px-4 py-3 text-right tabular-nums">{{ d.stunting_rate }}%</td>
                                <td class="px-5 py-3 text-right">
                                    <button
                                        type="button"
                                        class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-[11px] font-bold text-[#024425] cursor-pointer"
                                        @click="startEditDistrict(d)"
                                    >
                                        <Pencil class="w-3 h-3" /> Ubah
                                    </button>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </section>
            </div>

            <!-- TAB 2: TITIK LOKASI STRATEGIS -->
            <div v-else class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingPointId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingPointId ? 'Ubah Titik Lokasi Strategis' : 'Tambah Titik Lokasi Baru' }}</span>
                        </h3>
                        <button
                            v-if="editingPointId"
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="cancelEditPoint"
                        >
                            <X class="w-3.5 h-3.5" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitPoint" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lokasi *</label>
                            <input v-model="pointForm.name" type="text" required placeholder="Contoh: Bendungan Way Sekampung" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kategori *</label>
                            <select v-model="pointForm.category" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="c in categoryOptions" :key="c.value" :value="c.value">{{ c.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kecamatan *</label>
                            <select v-model="pointForm.district_name" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="d in districts" :key="d.id" :value="d.name">{{ d.name }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Latitude *</label>
                            <input v-model.number="pointForm.latitude" type="number" step="0.000001" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Longitude *</label>
                            <input v-model.number="pointForm.longitude" type="number" step="0.000001" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-6 flex items-end">
                            <button
                                type="button"
                                class="w-full sm:w-auto inline-flex items-center justify-center gap-2 px-4 py-2 rounded-md bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold transition-colors cursor-pointer"
                                @click="openMapPicker"
                            >
                                <Crosshair class="w-4 h-4" />
                                <span>Pilih Langsung Titik di Peta Satelit</span>
                            </button>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Alamat Singkat</label>
                            <input v-model="pointForm.address" type="text" placeholder="Jl. / Pekon / Kecamatan..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi Singkat</label>
                            <input v-model="pointForm.description" type="text" placeholder="Keterangan peran strategis lokasi pada peta..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="pointForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan titik di WebGIS publik</span>
                            </label>
                            <button
                                type="submit"
                                :disabled="pointForm.processing"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="pointForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingPointId ? 'Simpan Perubahan' : 'Tambah Lokasi' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul class="divide-y divide-slate-100">
                        <li
                            v-for="p in points"
                            :key="p.id"
                            class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70"
                        >
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold uppercase">{{ categoryLabel(p.category) }}</span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">Kec. {{ p.district_name }}</span>
                                    <span
                                        :class="[
                                            p.is_active
                                                ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                : 'bg-slate-100 text-slate-500 border-slate-200',
                                            'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                        ]"
                                    >
                                        <CheckCircle2 v-if="p.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ p.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                    <span class="text-[11px] font-mono text-slate-400">{{ p.latitude }}, {{ p.longitude }}</span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ p.name }}</h4>
                                <p v-if="p.address" class="text-[11px] text-slate-500">{{ p.address }}</p>
                            </div>

                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button
                                    type="button"
                                    :disabled="togglingId === p.id"
                                    class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                    @click="togglePoint(p)"
                                >
                                    {{ p.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button
                                    type="button"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                    @click="startEditPoint(p)"
                                >
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                    @click="deletePoint(p)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>

                <!-- TITIK TERSINKRON OTOMATIS DARI POTENSI DAERAH (ANTI DOUBLE JOB) -->
                <section
                    v-if="(syncedPotentials ?? []).length > 0"
                    class="bg-white rounded-md border border-emerald-200/80 shadow-2xs overflow-hidden"
                >
                    <div class="px-5 py-3.5 bg-emerald-50/70 border-b border-emerald-200/70 flex flex-col sm:flex-row sm:items-center justify-between gap-2">
                        <div>
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Tersinkron Otomatis dari Modul Potensi Daerah ({{ syncedPotentials?.length ?? 0 }} Titik)
                            </h3>
                            <p class="text-[11px] text-slate-600">
                                Titik di bawah ini otomatis muncul di peta <strong>/gis</strong> tanpa perlu diinput ulang. Ubah melalui menu Potensi Daerah.
                            </p>
                        </div>
                        <a
                            href="/admin/potensi-daerah"
                            class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold self-start sm:self-auto shrink-0"
                        >
                            <span>Kelola di Potensi Daerah</span>
                            <ExternalLink class="w-3 h-3" />
                        </a>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li
                            v-for="sp in syncedPotentials"
                            :key="`sp-${sp.id}`"
                            class="px-5 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2 hover:bg-slate-50/70"
                        >
                            <div class="space-y-0.5 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#006c3a] text-white text-[10px] font-bold uppercase">
                                        Sinkron: {{ categoryLabel(sp.sector) }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                        Kec. {{ sp.district_name }}
                                    </span>
                                    <span class="text-[11px] font-mono text-slate-400">
                                        {{ sp.latitude }}, {{ sp.longitude }}
                                    </span>
                                </div>
                                <h4 class="text-xs font-bold text-slate-900">{{ sp.name }}</h4>
                            </div>
                            <span
                                :class="[
                                    sp.is_active ? 'text-[#006c3a] bg-emerald-50 border-emerald-200' : 'text-slate-500 bg-slate-100 border-slate-200',
                                    'px-2 py-0.5 rounded-xs border text-[10px] font-bold self-start sm:self-center shrink-0',
                                ]"
                            >
                                {{ sp.is_active ? 'Tampil di /gis' : 'Disembunyikan' }}
                            </span>
                        </li>
                    </ul>
                </section>
            </div>
        </div>

        <!-- MODAL PILIH TITIK KOORDINAT LANGSUNG DARI PETA SATELIT -->
        <Teleport to="body">
            <div
                v-if="isPickerOpen"
                class="fixed inset-0 z-[100] bg-slate-950/70 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="closeMapPicker"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-4xl overflow-hidden flex flex-col max-h-[92vh]">
                    <!-- Modal Header -->
                    <div class="px-5 py-3.5 bg-[#024425] text-white flex flex-wrap items-center justify-between gap-3">
                        <div class="flex items-center gap-2">
                            <Crosshair class="w-4 h-4 text-emerald-300" />
                            <div>
                                <h4 class="text-sm font-bold leading-tight">Pilih Titik Lokasi di Peta Satelit</h4>
                                <p class="text-[11px] text-emerald-200/90">
                                    Klik di lokasi tujuan atau geser (drag) pin untuk menentukan koordinat presisi.
                                </p>
                            </div>
                        </div>

                        <div class="flex items-center gap-2">
                            <div class="inline-flex items-center bg-white/15 p-0.5 rounded-sm text-[11px] font-bold">
                                <button
                                    type="button"
                                    :class="[
                                        pickerBasemap === 'satellite' ? 'bg-white text-[#024425]' : 'text-emerald-100',
                                        'px-2.5 py-1 rounded-xs cursor-pointer',
                                    ]"
                                    @click="applyPickerBasemap('satellite')"
                                >
                                    Citra Satelit
                                </button>
                                <button
                                    type="button"
                                    :class="[
                                        pickerBasemap === 'osm' ? 'bg-white text-[#024425]' : 'text-emerald-100',
                                        'px-2.5 py-1 rounded-xs cursor-pointer',
                                    ]"
                                    @click="applyPickerBasemap('osm')"
                                >
                                    Peta Jalan (OSM)
                                </button>
                            </div>

                            <button
                                type="button"
                                class="p-1.5 rounded-xs hover:bg-white/15 text-emerald-100 cursor-pointer"
                                @click="closeMapPicker"
                            >
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <!-- Map Canvas -->
                    <div class="relative h-[380px] sm:h-[460px] w-full bg-slate-900">
                        <div ref="pickerMapEl" class="w-full h-full z-10" />
                    </div>

                    <!-- Footer Coordinates & Confirm -->
                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <div class="flex flex-wrap items-center gap-3 text-xs">
                            <span class="px-2.5 py-1 rounded-xs bg-white border border-slate-200 font-mono font-bold text-[#024425]">
                                Lat: {{ pickerLat }}
                            </span>
                            <span class="px-2.5 py-1 rounded-xs bg-white border border-slate-200 font-mono font-bold text-[#024425]">
                                Lng: {{ pickerLng }}
                            </span>
                        </div>

                        <div class="flex items-center justify-end gap-2">
                            <button
                                type="button"
                                class="px-4 py-2 rounded-sm border border-slate-300 bg-white hover:bg-slate-100 text-xs font-semibold text-slate-700 cursor-pointer"
                                @click="closeMapPicker"
                            >
                                Batal
                            </button>
                            <button
                                type="button"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                                @click="confirmPickedCoords"
                            >
                                <Check class="w-4 h-4" />
                                <span>Gunakan Koordinat Ini</span>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </Teleport>
    </AdminLayout>
</template>
