<script setup lang="ts">
import { nextTick, onUnmounted, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import {
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    Sprout,
    PlayCircle,
    Image as ImageIcon,
    Upload,
    ExternalLink,
    Crosshair,
    Check,
} from 'lucide-vue-next';

interface PotentialItem {
    id: string;
    sector: string;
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
    is_active: boolean;
}

interface PotentialMediaItem {
    id: string;
    media_type: string;
    sector: string;
    title: string;
    caption: string | null;
    youtube_url: string | null;
    image_path: string | null;
    sort_order: number;
    is_active: boolean;
}

interface GisDistrictItem {
    id: string;
    name: string;
}

interface PendingGisPoint {
    id: string;
    name: string;
    sector: string;
    district_name: string;
    latitude: number;
    longitude: number;
    address: string;
    description: string | null;
    is_active: boolean;
}

interface Props {
    potentials: PotentialItem[];
    media: PotentialMediaItem[];
    districts: GisDistrictItem[];
    pendingGisPoints?: PendingGisPoint[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Potensi Daerah' },
];

const activeTab = ref<'potentials' | 'media'>('potentials');
const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const previewImage = ref<string | null>(null);
const fileInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    sector: 'pertanian',
    title: '',
    district_name: props.districts[0]?.name ?? 'Pringsewu',
    summary: '',
    details: '',
    metric_label: '',
    metric_value: '',
    investment_opportunity: '',
    latitude: -5.3578 as number | null,
    longitude: 104.9746 as number | null,
    sort_order: 7,
    is_active: true,
    image_file: null as File | null,
});

const onSelectPotentialImg = (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    form.image_file = file;
    previewImage.value = URL.createObjectURL(file);
};

const sectorLabel = (sec: string) => {
    switch (sec) {
        case 'pertanian':
            return 'Pertanian & Pangan';
        case 'perikanan':
            return 'Perikanan Air Tawar';
        case 'umkm':
            return 'UMKM & Ekonomi Kreatif';
        case 'pariwisata':
            return 'Pariwisata & Ikon Daerah';
        default:
            return sec;
    }
};

const fillFromGisPoint = (gp: PendingGisPoint) => {
    editingId.value = null;
    form.sector = gp.sector;
    form.title = gp.name;
    form.district_name = gp.district_name;
    form.latitude = gp.latitude;
    form.longitude = gp.longitude;
    const baseDesc = (gp.description || '').trim();
    const baseAddr = (gp.address || '').trim();
    form.summary =
        baseDesc.length >= 10
            ? baseDesc
            : `${gp.name} di Kecamatan ${gp.district_name}${baseAddr ? ` (${baseAddr})` : ''}.`;
    form.details =
        baseDesc && baseAddr
            ? `${baseDesc}\n\nLokasi: ${baseAddr}, Kecamatan ${gp.district_name}, Kabupaten Pringsewu.`
            : form.summary;
    form.metric_label = '';
    form.metric_value = '';
    form.investment_opportunity = '';
    form.is_active = true;
    form.image_file = null;
    previewImage.value = null;
    if (fileInputRef.value) fileInputRef.value.value = '';
    window.scrollTo({ top: 0, behavior: 'smooth' });
    notify.info(
        'Data WebGIS Dimuat ke Formulir',
        'Silakan lengkapi foto, metrik utama, dan uraian detail lalu klik "Tambah Potensi".'
    );
};

const startEdit = (item: PotentialItem) => {
    editingId.value = item.id;
    form.sector = item.sector;
    form.title = item.title;
    form.district_name = item.district_name;
    form.summary = item.summary;
    form.details = item.details;
    form.metric_label = item.metric_label ?? '';
    form.metric_value = item.metric_value ?? '';
    form.investment_opportunity = item.investment_opportunity ?? '';
    form.latitude = item.latitude;
    form.longitude = item.longitude;
    form.sort_order = item.sort_order;
    form.is_active = item.is_active;
    form.image_file = null;
    previewImage.value = item.image_path;
    if (fileInputRef.value) fileInputRef.value.value = '';
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.sector = 'pertanian';
    form.district_name = props.districts[0]?.name ?? 'Pringsewu';
    form.latitude = -5.3578;
    form.longitude = 104.9746;
    form.is_active = true;
    form.image_file = null;
    previewImage.value = null;
    if (fileInputRef.value) fileInputRef.value.value = '';
};

const submitPotential = () => {
    if (form.processing) return;
    const url = editingId.value ? `/admin/potensi-daerah/${editingId.value}` : '/admin/potensi-daerah';
    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Potensi Diperbarui' : 'Potensi Ditambahkan',
                'Data potensi daerah berhasil disimpan.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    });
};

const handleToggle = (item: PotentialItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;
    router.patch(
        `/admin/potensi-daerah/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `"${item.title}" diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (item: PotentialItem) => {
    const ok = await confirmAction({
        title: 'Hapus Potensi Daerah?',
        text: `"${item.title}" akan dihapus dari halaman Potensi Daerah.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/potensi-daerah/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', 'Potensi daerah berhasil dihapus.');
            if (editingId.value === item.id) cancelEdit();
        },
    });
};

// --- MEDIA (VIDEO YOUTUBE & FOTO) ---
const editingMediaId = ref<string | null>(null);
const togglingMediaId = ref<string | null>(null);

const mediaForm = useForm({
    media_type: 'video',
    sector: 'pariwisata',
    title: '',
    caption: '',
    youtube_url: '',
    sort_order: 1,
    is_active: true,
    image_file: null as File | null,
});
const mediaPreview = ref<string | null>(null);
const mediaFileRef = ref<HTMLInputElement | null>(null);

const onSelectMediaImg = (event: Event) => {
    const file = (event.target as HTMLInputElement).files?.[0];
    if (!file) return;
    mediaForm.image_file = file;
    mediaPreview.value = URL.createObjectURL(file);
};

const startEditMedia = (m: PotentialMediaItem) => {
    editingMediaId.value = m.id;
    mediaForm.media_type = m.media_type;
    mediaForm.sector = m.sector;
    mediaForm.title = m.title;
    mediaForm.caption = m.caption ?? '';
    mediaForm.youtube_url = m.youtube_url ?? '';
    mediaForm.sort_order = m.sort_order;
    mediaForm.is_active = m.is_active;
    mediaForm.image_file = null;
    mediaPreview.value = m.image_path;
    if (mediaFileRef.value) mediaFileRef.value.value = '';
    mediaForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditMedia = () => {
    editingMediaId.value = null;
    mediaForm.reset();
    mediaForm.media_type = 'video';
    mediaForm.sector = 'pariwisata';
    mediaForm.sort_order = 1;
    mediaForm.is_active = true;
    mediaForm.image_file = null;
    mediaPreview.value = null;
    if (mediaFileRef.value) mediaFileRef.value.value = '';
    mediaForm.clearErrors();
};

const submitMedia = () => {
    if (mediaForm.processing) return;
    const url = editingMediaId.value
        ? `/admin/potensi-daerah/media/${editingMediaId.value}`
        : '/admin/potensi-daerah/media';

    mediaForm.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingMediaId.value ? 'Media Diperbarui' : 'Media Ditambahkan',
                'Video/Foto galeri potensi daerah tersimpan.'
            );
            cancelEditMedia();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan Media', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    });
};

const toggleMedia = (m: PotentialMediaItem) => {
    if (togglingMediaId.value) return;
    togglingMediaId.value = m.id;
    router.patch(
        `/admin/potensi-daerah/media/${m.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Media Diperbarui', `"${m.title}" diperbarui.`),
            onFinish: () => {
                togglingMediaId.value = null;
            },
        }
    );
};

const deleteMedia = async (m: PotentialMediaItem) => {
    const ok = await confirmAction({
        title: 'Hapus Item Galeri?',
        text: `"${m.title}" akan dihapus dari galeri potensi daerah.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/potensi-daerah/media/${m.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Media Dihapus', 'Item galeri berhasil dihapus.');
            if (editingMediaId.value === m.id) cancelEditMedia();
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
    pickerLat.value = Number(form.latitude) || -5.3578;
    pickerLng.value = Number(form.longitude) || 104.9746;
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
    form.latitude = pickerLat.value;
    form.longitude = pickerLng.value;
    closeMapPicker();
    notify.success(
        'Koordinat Dipilih',
        `Latitude ${form.latitude}, Longitude ${form.longitude} otomatis terisi.`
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
    <Head title="Potensi Daerah - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Potensi Daerah" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Potensi Daerah &amp; Galeri Foto/Video
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Kelola potensi unggulan per sektor (dengan koordinat peta WebGIS) serta galeri video YouTube &amp; foto dokumentasi.
                    </p>
                </div>
                <a
                    href="/potensi-daerah"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Sprout class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'potentials'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'potentials'"
                >
                    <Sprout class="w-4 h-4" />
                    <span>Potensi Unggulan ({{ potentials.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'media'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'media'"
                >
                    <PlayCircle class="w-4 h-4" />
                    <span>Galeri Video YouTube &amp; Foto ({{ media.length }})</span>
                </button>
            </div>

            <!-- TAB 1: POTENSI UNGGULAN -->
            <div v-if="activeTab === 'potentials'" class="space-y-6">
                <!-- ANTREAN TITIK WEBGIS YANG BELUM DILENGKAPI DI POTENSI DAERAH -->
                <section
                    v-if="(pendingGisPoints ?? []).length > 0"
                    class="bg-white rounded-md border border-amber-300/90 shadow-2xs overflow-hidden"
                >
                    <div class="px-5 py-3.5 bg-amber-50/90 border-b border-amber-200 flex flex-col sm:flex-row sm:items-center justify-between gap-2">
                        <div>
                            <h3 class="text-xs font-extrabold uppercase tracking-wider text-amber-900">
                                Data Baru dari WebGIS — Perlu Dilengkapi ({{ pendingGisPoints?.length ?? 0 }} Titik)
                            </h3>
                            <p class="text-[11px] text-amber-800/90 mt-0.5">
                                Titik berikut ditambahkan melalui <strong>/admin/gis</strong> pada kategori Potensi Daerah namun belum memiliki profil lengkap (foto, metrik, &amp; peluang investasi). Klik <strong>Lengkapi &amp; Publikasikan</strong> untuk mengisi formulir otomatis.
                            </p>
                        </div>
                        <a
                            href="/admin/gis"
                            class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs bg-white hover:bg-amber-100 border border-amber-300 text-amber-900 text-[11px] font-bold self-start sm:self-auto shrink-0"
                        >
                            <span>Buka Admin GIS</span>
                            <ExternalLink class="w-3 h-3" />
                        </a>
                    </div>
                    <ul class="divide-y divide-amber-100">
                        <li
                            v-for="gp in pendingGisPoints"
                            :key="`pending-${gp.id}`"
                            class="px-5 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-amber-50/40"
                        >
                            <div class="space-y-0.5 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#006c3a] text-white text-[10px] font-bold uppercase">
                                        {{ sectorLabel(gp.sector) }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                        Kec. {{ gp.district_name }}
                                    </span>
                                    <span class="text-[11px] font-mono text-slate-400">
                                        {{ gp.latitude }}, {{ gp.longitude }}
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ gp.name }}</h4>
                                <p v-if="gp.description || gp.address" class="text-[11px] text-slate-500 line-clamp-1">
                                    {{ gp.description || gp.address }}
                                </p>
                            </div>
                            <button
                                type="button"
                                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold shrink-0 self-end sm:self-center cursor-pointer transition-colors"
                                @click="fillFromGisPoint(gp)"
                            >
                                <Plus class="w-3.5 h-3.5" />
                                <span>Lengkapi &amp; Publikasikan</span>
                            </button>
                        </li>
                    </ul>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingId ? 'Ubah Potensi Daerah' : 'Tambah Potensi Daerah Baru' }}</span>
                        </h3>
                        <button v-if="editingId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEdit">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitPotential" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Sektor *</label>
                            <select v-model="form.sector" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="pertanian">Pertanian &amp; Pangan</option>
                                <option value="perikanan">Perikanan Air Tawar</option>
                                <option value="umkm">UMKM &amp; Ekonomi Kreatif</option>
                                <option value="pariwisata">Pariwisata &amp; Investasi</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Potensi Unggulan *</label>
                            <input v-model="form.title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kecamatan *</label>
                            <select v-model="form.district_name" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="d in districts" :key="d.id" :value="d.name">{{ d.name }}</option>
                            </select>
                        </div>

                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Label Metrik</label>
                            <input v-model="form.metric_label" type="text" placeholder="Produksi Padi / Pelaku UMKM" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Angka / Nilai Utama</label>
                            <input v-model="form.metric_value" type="text" placeholder="11.215+ Unit / Surplus" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Latitude (Peta)</label>
                            <input v-model.number="form.latitude" type="number" step="0.000001" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Longitude (Peta)</label>
                            <input v-model.number="form.longitude" type="number" step="0.000001" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12 flex flex-wrap items-center justify-between gap-2">
                            <button
                                type="button"
                                class="inline-flex items-center justify-center gap-2 px-4 py-2 rounded-md bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold transition-colors cursor-pointer"
                                @click="openMapPicker"
                            >
                                <Crosshair class="w-4 h-4" />
                                <span>Pilih Langsung Titik di Peta Satelit</span>
                            </button>
                            <span class="text-[11px] text-slate-400">
                                Klik untuk menandai lokasi langsung di peta citra satelit Kabupaten Pringsewu.
                            </span>
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Peluang Investasi &amp; Pengembangan</label>
                            <input v-model="form.investment_opportunity" type="text" placeholder="Contoh: Hilirisasi beras organik, cold storage, dermaga wisata..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan Singkat *</label>
                            <textarea v-model="form.summary" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Uraian Detail Potensi *</label>
                            <textarea v-model="form.details" rows="3" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-8 flex items-center gap-3">
                            <div class="w-28 aspect-[16/10] rounded-sm border border-dashed border-slate-300 bg-slate-50 overflow-hidden flex items-center justify-center shrink-0">
                                <img v-if="previewImage" :src="previewImage" alt="Preview" class="w-full h-full object-cover" />
                                <ImageIcon v-else class="w-5 h-5 text-slate-400" />
                            </div>
                            <div>
                                <label for="pot_img_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors">
                                    <Upload class="w-3.5 h-3.5" />
                                    <span>{{ previewImage ? 'Ganti Foto' : 'Unggah Foto' }}</span>
                                </label>
                                <input id="pot_img_upload" ref="fileInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectPotentialImg" />
                            </div>
                        </div>

                        <div class="md:col-span-4 flex items-end justify-between gap-3">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer pb-2">
                                <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Aktif</span>
                            </label>
                            <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingId ? 'Simpan Perubahan' : 'Tambah Potensi' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul class="divide-y divide-slate-100">
                        <li v-for="item in potentials" :key="item.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="flex items-start gap-3 min-w-0">
                                <div v-if="item.image_path" class="w-16 h-11 rounded-xs bg-slate-100 border border-slate-200 overflow-hidden shrink-0 hidden sm:block">
                                    <img :src="item.image_path" :alt="item.title" class="w-full h-full object-cover" />
                                </div>
                                <div class="min-w-0 space-y-1">
                                    <div class="flex flex-wrap items-center gap-1.5">
                                        <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold uppercase">{{ item.sector }}</span>
                                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">Kec. {{ item.district_name }}</span>
                                        <span :class="[item.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                            <CheckCircle2 v-if="item.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                            <PauseCircle v-else class="w-2.5 h-2.5" />
                                            <span>{{ item.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                        </span>
                                    </div>
                                    <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ item.title }}</h4>
                                    <p class="text-[11px] text-slate-500 line-clamp-1">{{ item.summary }}</p>
                                </div>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button type="button" :disabled="togglingId === item.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="handleToggle(item)">
                                    {{ item.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEdit(item)">
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="handleDelete(item)">
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>
            </div>

            <!-- TAB 2: GALERI VIDEO YOUTUBE & FOTO -->
            <div v-else class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-4 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingMediaId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingMediaId ? 'Ubah Video YouTube / Foto Galeri' : 'Tambah Video YouTube atau Foto Galeri Potensi' }}</span>
                        </h3>
                        <button
                            v-if="editingMediaId"
                            type="button"
                            class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="cancelEditMedia"
                        >
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>
                    <form @submit.prevent="submitMedia" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Media *</label>
                            <select v-model="mediaForm.media_type" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="video">Video YouTube (Embed)</option>
                                <option value="photo">Foto Galeri (Upload)</option>
                            </select>
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Sektor</label>
                            <select v-model="mediaForm.sector" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="pertanian">Pertanian &amp; Pangan</option>
                                <option value="perikanan">Perikanan</option>
                                <option value="umkm">UMKM</option>
                                <option value="pariwisata">Pariwisata</option>
                            </select>
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Video / Foto *</label>
                            <input v-model="mediaForm.title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div v-if="mediaForm.media_type === 'video'" class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tautan Video YouTube *</label>
                            <input v-model="mediaForm.youtube_url" type="url" required placeholder="https://www.youtube.com/watch?v=..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div v-else class="md:col-span-6 flex items-center gap-3">
                            <div class="w-24 aspect-[4/3] rounded-sm border border-dashed border-slate-300 bg-slate-50 overflow-hidden flex items-center justify-center shrink-0">
                                <img v-if="mediaPreview" :src="mediaPreview" alt="Preview" class="w-full h-full object-cover" />
                                <ImageIcon v-else class="w-4 h-4 text-slate-400" />
                            </div>
                            <label for="media_photo_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer">
                                <Upload class="w-3.5 h-3.5" /> {{ mediaPreview ? 'Ganti Foto' : 'Unggah Foto' }}
                            </label>
                            <input id="media_photo_upload" ref="mediaFileRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectMediaImg" />
                        </div>

                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Keterangan / Caption</label>
                            <input v-model="mediaForm.caption" type="text" placeholder="Keterangan singkat..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12 flex items-center justify-between gap-3">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="mediaForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan di halaman publik</span>
                            </label>
                            <button type="submit" :disabled="mediaForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="mediaForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else-if="editingMediaId" class="w-3.5 h-3.5" />
                                <Plus v-else class="w-3.5 h-3.5" />
                                <span>{{ editingMediaId ? 'Simpan Perubahan' : 'Tambahkan ke Galeri' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <ul class="divide-y divide-slate-100">
                        <li
                            v-for="m in media"
                            :key="m.id"
                            :class="[
                                editingMediaId === m.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50/70',
                                'px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3',
                            ]"
                        >
                            <div class="flex items-start gap-3 min-w-0">
                                <div v-if="m.media_type === 'photo' && m.image_path" class="w-16 h-11 rounded-xs bg-slate-100 border border-slate-200 overflow-hidden shrink-0 hidden sm:block">
                                    <img :src="m.image_path" :alt="m.title" class="w-full h-full object-cover" />
                                </div>
                                <div class="min-w-0 space-y-1">
                                    <div class="flex flex-wrap items-center gap-1.5">
                                        <span :class="[m.media_type === 'video' ? 'bg-rose-700' : 'bg-[#006c3a]', 'px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase']">
                                            {{ m.media_type === 'video' ? 'YouTube Video' : 'Foto Galeri' }}
                                        </span>
                                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold uppercase">{{ m.sector }}</span>
                                        <span
                                            :class="[
                                                m.is_active
                                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                    : 'bg-slate-100 text-slate-500 border-slate-200',
                                                'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                            ]"
                                        >
                                            <CheckCircle2 v-if="m.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                            <PauseCircle v-else class="w-2.5 h-2.5" />
                                            <span>{{ m.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                        </span>
                                    </div>
                                    <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ m.title }}</h4>
                                    <p class="text-[11px] text-slate-500 truncate max-w-xl">{{ m.youtube_url || m.caption }}</p>
                                </div>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button
                                    type="button"
                                    :disabled="togglingMediaId === m.id"
                                    class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                    @click="toggleMedia(m)"
                                >
                                    {{ m.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button
                                    type="button"
                                    title="Ubah"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                    @click="startEditMedia(m)"
                                >
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    title="Hapus"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                    @click="deleteMedia(m)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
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
                    <div class="px-5 py-3.5 bg-[#024425] text-white flex flex-wrap items-center justify-between gap-3">
                        <div class="flex items-center gap-2">
                            <Crosshair class="w-4 h-4 text-emerald-300" />
                            <div>
                                <h4 class="text-sm font-bold leading-tight">Pilih Titik Lokasi Potensi di Peta Satelit</h4>
                                <p class="text-[11px] text-emerald-200/90">
                                    Klik di lokasi potensi atau geser (drag) pin untuk mengisi koordinat otomatis.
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

                    <div class="relative h-[380px] sm:h-[460px] w-full bg-slate-900">
                        <div ref="pickerMapEl" class="w-full h-full z-10" />
                    </div>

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
