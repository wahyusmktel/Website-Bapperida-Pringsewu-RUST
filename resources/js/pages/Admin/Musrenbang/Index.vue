<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import RichTextEditor from '@/components/RichTextEditor.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import 'leaflet/dist/leaflet.css';
import {
    ClipboardList,
    Send,
    CalendarClock,
    Loader2,
    Trash2,
    ExternalLink,
    X,
    CheckCircle2,
    MapPin,
    Upload,
    Image as ImageIcon,
    Save,
    Lock,
    Eye,
    FileText,
    Download,
    Search,
    ChevronDown,
    Check,
    Satellite,
    Building2,
    Phone,
} from 'lucide-vue-next';

interface MusrenbangItem {
    id: string;
    ticket_code: string;
    planning_year: number;
    stage_level: string;
    district_name: string;
    village_name: string;
    sector: string;
    title: string;
    location_detail: string;
    latitude: number | null;
    longitude: number | null;
    volume_unit: string;
    estimated_budget: number;
    description: string;
    proposer_name: string;
    proposer_role: string;
    proposer_phone: string;
    photo_path: string | null;
    proposal_pdf_path: string | null;
    target_opd: string;
    status: string;
    verifier_notes: string | null;
    created_at: string;
}

interface GisDistrictItem {
    id: string;
    name: string;
}

interface MusrenbangWindow {
    is_open: boolean;
    manual_enabled: boolean;
    planning_year: number;
    open_at: string | null;
    close_at: string | null;
}

interface VillageOption {
    code: string;
    name: string;
}

interface DistrictWithVillages {
    code: string;
    name: string;
    villages: VillageOption[];
}

interface Props {
    proposals: MusrenbangItem[];
    districts: GisDistrictItem[];
    musrenbangWindow: MusrenbangWindow;
}

const props = defineProps<Props>();
const page = usePage();
const authUser = computed(
    () =>
        (page.props.auth as {
            user?: {
                id: string;
                name: string;
                role: string;
                district_name?: string | null;
                village_name?: string | null;
            };
        })?.user
);

const isSuperAdmin = computed(() => authUser.value?.role === 'super_admin');
const isKecamatan = computed(() => authUser.value?.role === 'admin_kecamatan');
const isPekon = computed(() => authUser.value?.role === 'admin_pekon');

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'E-Musrenbang RKPD' },
];

const initialTab =
    typeof window !== 'undefined' && new URLSearchParams(window.location.search).get('tab') === 'ajukan'
        ? 'ajukan'
        : 'daftar';
const activeTab = ref<'daftar' | 'ajukan' | 'jadwal'>(initialTab);

// --- API 131 PEKON/KELURAHAN KABUPATEN PRINGSEWU ---
const allDistricts = ref<DistrictWithVillages[]>([]);
const districtSearch = ref('');
const villageSearch = ref('');
const isDistrictDropdownOpen = ref(false);
const isVillageDropdownOpen = ref(false);
const districtDropdownRef = ref<HTMLElement | null>(null);
const villageDropdownRef = ref<HTMLElement | null>(null);
const districtSearchInputRef = ref<HTMLInputElement | null>(null);
const villageSearchInputRef = ref<HTMLInputElement | null>(null);

const toggleDistrictDropdown = async () => {
    if (!isSuperAdmin.value) return;
    isVillageDropdownOpen.value = false;
    isDistrictDropdownOpen.value = !isDistrictDropdownOpen.value;
    if (isDistrictDropdownOpen.value) {
        districtSearch.value = '';
        await nextTick();
        districtSearchInputRef.value?.focus();
    }
};

const toggleVillageDropdown = async () => {
    if (isPekon.value) return;
    isDistrictDropdownOpen.value = false;
    isVillageDropdownOpen.value = !isVillageDropdownOpen.value;
    if (isVillageDropdownOpen.value) {
        villageSearch.value = '';
        await nextTick();
        villageSearchInputRef.value?.focus();
    }
};

const selectDistrict = (name: string) => {
    createForm.district_name = name;
    isDistrictDropdownOpen.value = false;
    districtSearch.value = '';
    onDistrictSelectChange();
};

const selectVillage = (name: string) => {
    createForm.village_name = name;
    isVillageDropdownOpen.value = false;
    villageSearch.value = '';
};

const handleOutsideDropdownClick = (e: MouseEvent) => {
    const target = e.target as Node;
    if (districtDropdownRef.value && !districtDropdownRef.value.contains(target)) {
        isDistrictDropdownOpen.value = false;
    }
    if (villageDropdownRef.value && !villageDropdownRef.value.contains(target)) {
        isVillageDropdownOpen.value = false;
    }
};

const handleDropdownEsc = (e: KeyboardEvent) => {
    if (e.key === 'Escape') {
        isDistrictDropdownOpen.value = false;
        isVillageDropdownOpen.value = false;
    }
};

onMounted(async () => {
    document.addEventListener('click', handleOutsideDropdownClick);
    document.addEventListener('keydown', handleDropdownEsc);
    try {
        const res = await fetch('/api/wilayah/pringsewu/pekon');
        if (res.ok) {
            const data = await res.json();
            allDistricts.value = data.districts ?? [];
            if (!createForm.village_name && availableVillages.value.length > 0 && !isPekon.value) {
                createForm.village_name = availableVillages.value[0].name;
            }
        }
    } catch {
        // ignore
    }
});

// --- TAB 2: FORM PENGAJUAN USULAN BARU ---
const sectors = [
    'Infrastruktur & Jalan',
    'Pertanian & Irigasi',
    'Air Bersih & Sanitasi',
    'Pendidikan',
    'Kesehatan & Stunting',
    'UMKM & Ekonomi',
    'Lingkungan & Kebencanaan',
];

const photoPreview = ref<string | null>(null);
const photoInputRef = ref<HTMLInputElement | null>(null);
const pdfFileName = ref<string | null>(null);
const pdfInputRef = ref<HTMLInputElement | null>(null);

const createForm = useForm({
    planning_year: props.musrenbangWindow.planning_year || 2027,
    stage_level: isPekon.value ? 'pekon' : isKecamatan.value ? 'kecamatan' : 'pekon',
    district_name: authUser.value?.district_name || props.districts[0]?.name || 'Gadingrejo',
    village_name: authUser.value?.village_name || '',
    sector: 'Infrastruktur & Jalan',
    title: '',
    location_detail: '',
    latitude: -5.3585 as number | null,
    longitude: 104.9744 as number | null,
    volume_unit: '',
    estimated_budget: 250000000,
    description: '',
    proposer_name: authUser.value?.name || '',
    proposer_role: isPekon.value
        ? 'Operator Pekon / Kelurahan'
        : isKecamatan.value
          ? 'Admin Kecamatan'
          : 'BAPPERIDA Kabupaten Pringsewu',
    proposer_phone: '',
    pdf_file: null as File | null,
    photo_file: null as File | null,
});

// Filtered Kecamatan & Pekon with search (inside dropdown)
const filteredDistrictOptions = computed<DistrictWithVillages[]>(() => {
    const q = districtSearch.value.trim().toLowerCase();
    if (!q) return allDistricts.value;
    return allDistricts.value.filter((d) => d.name.toLowerCase().includes(q));
});

const availableVillages = computed<VillageOption[]>(() => {
    const found = allDistricts.value.find((d) => d.name === createForm.district_name);
    return found?.villages ?? [];
});

const filteredVillageOptions = computed<VillageOption[]>(() => {
    const q = villageSearch.value.trim().toLowerCase();
    if (!q) return availableVillages.value;
    return availableVillages.value.filter((v) => v.name.toLowerCase().includes(q));
});

const onDistrictSelectChange = () => {
    villageSearch.value = '';
    if (!isPekon.value) {
        createForm.village_name = availableVillages.value[0]?.name ?? '';
    }
};

// Format Rupiah Live Input
const formattedBudget = computed({
    get: () => {
        const num = Number(createForm.estimated_budget) || 0;
        return num > 0 ? 'Rp ' + num.toLocaleString('id-ID') : '';
    },
    set: (val: string) => {
        const digits = val.replace(/\D/g, '');
        createForm.estimated_budget = digits ? parseInt(digits, 10) : 0;
    },
});

const onBudgetInput = (e: Event) => {
    const target = e.target as HTMLInputElement;
    const digits = target.value.replace(/\D/g, '');
    const numeric = digits ? parseInt(digits, 10) : 0;
    createForm.estimated_budget = numeric;
    target.value = numeric > 0 ? 'Rp ' + numeric.toLocaleString('id-ID') : '';
};

// Format Nomor HP Indonesia (Angka Saja)
const formatIndoPhone = (digits: string): string => {
    const clean = digits.replace(/\D/g, '').slice(0, 14);
    if (!clean) return '';
    if (clean.length <= 4) return clean;
    if (clean.length <= 8) return `${clean.slice(0, 4)}-${clean.slice(4)}`;
    return `${clean.slice(0, 4)}-${clean.slice(4, 8)}-${clean.slice(8)}`;
};

const phoneDisplay = ref('');
const onPhoneInput = (e: Event) => {
    const target = e.target as HTMLInputElement;
    const digits = target.value.replace(/\D/g, '').slice(0, 14);
    createForm.proposer_phone = digits;
    const formatted = formatIndoPhone(digits);
    phoneDisplay.value = formatted;
    target.value = formatted;
};

const onSelectPdf = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.type !== 'application/pdf' && !file.name.toLowerCase().endsWith('.pdf')) {
        notify.error('Format Tidak Valid', 'File usulan wajib berformat PDF (.pdf).');
        if (pdfInputRef.value) pdfInputRef.value.value = '';
        return;
    }
    if (file.size > 10 * 1024 * 1024) {
        notify.error('Ukuran Terlalu Besar', 'Maksimal ukuran berkas PDF usulan adalah 10 MB.');
        if (pdfInputRef.value) pdfInputRef.value.value = '';
        return;
    }
    createForm.pdf_file = file;
    pdfFileName.value = `${file.name} (${(file.size / 1024 / 1024).toFixed(2)} MB)`;
};

const onSelectPhoto = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    createForm.photo_file = file;
    photoPreview.value = URL.createObjectURL(file);
};

// --- PETA SATELIT PICKER (RED LOCATION PIN) ---
const isMapModalOpen = ref(false);
const mapPickerContainer = ref<HTMLDivElement | null>(null);
let pickerMap: import('leaflet').Map | null = null;
let pickerMarker: import('leaflet').Marker | null = null;
const tempLat = ref(-5.3585);
const tempLng = ref(104.9744);

const openSatelliteMapPicker = async () => {
    tempLat.value = createForm.latitude ?? -5.3585;
    tempLng.value = createForm.longitude ?? 104.9744;
    isMapModalOpen.value = true;
    await nextTick();
    await initSatellitePicker();
};

const initSatellitePicker = async () => {
    if (!mapPickerContainer.value) return;
    const L = await import('leaflet');

    if (pickerMap) {
        pickerMap.remove();
        pickerMap = null;
    }

    pickerMap = L.map(mapPickerContainer.value, {
        center: [tempLat.value, tempLng.value],
        zoom: 15,
    });

    // Esri World Imagery (Satelit) + Labels
    L.tileLayer('https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}', {
        attribution: 'Tiles &copy; Esri',
        maxZoom: 19,
    }).addTo(pickerMap);

    L.tileLayer('https://{s}.basemaps.cartocdn.com/light_only_labels/{z}/{x}/{y}{r}.png', {
        maxZoom: 19,
    }).addTo(pickerMap);

    // Icon Pin Lokasi Warna Merah (#dc2626) agar mencolok di atas peta satelit
    const redPinIcon = L.divIcon({
        className: 'musrenbang-red-pin',
        html: `<div style="display:flex;align-items:center;justify-content:center;filter:drop-shadow(0 3px 6px rgba(0,0,0,0.45));">
            <svg xmlns="http://www.w3.org/2000/svg" width="36" height="36" viewBox="0 0 24 24" fill="#dc2626" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                <path d="M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0Z"/>
                <circle cx="12" cy="10" r="3" fill="#ffffff"/>
            </svg>
        </div>`,
        iconSize: [36, 36],
        iconAnchor: [18, 36],
    });

    pickerMarker = L.marker([tempLat.value, tempLng.value], {
        icon: redPinIcon,
        draggable: true,
    }).addTo(pickerMap);

    pickerMarker.on('dragend', () => {
        const pos = pickerMarker?.getLatLng();
        if (pos) {
            tempLat.value = Number(pos.lat.toFixed(6));
            tempLng.value = Number(pos.lng.toFixed(6));
        }
    });

    pickerMap.on('click', (ev: import('leaflet').LeafletMouseEvent) => {
        tempLat.value = Number(ev.latlng.lat.toFixed(6));
        tempLng.value = Number(ev.latlng.lng.toFixed(6));
        pickerMarker?.setLatLng([tempLat.value, tempLng.value]);
    });

    setTimeout(() => pickerMap?.invalidateSize(), 180);
};

const confirmPickedCoords = () => {
    createForm.latitude = tempLat.value;
    createForm.longitude = tempLng.value;
    closeSatelliteMapPicker();
    notify.success('Titik Koordinat Dipilih', `Lokasi diset ke ${tempLat.value}, ${tempLng.value}.`);
};

const closeSatelliteMapPicker = () => {
    isMapModalOpen.value = false;
    if (pickerMap) {
        pickerMap.remove();
        pickerMap = null;
    }
};

onUnmounted(() => {
    document.removeEventListener('click', handleOutsideDropdownClick);
    document.removeEventListener('keydown', handleDropdownEsc);
    if (pickerMap) {
        pickerMap.remove();
        pickerMap = null;
    }
});

const submitNewProposal = () => {
    if (createForm.processing) return;
    if (!createForm.pdf_file) {
        notify.warning('Berkas PDF Wajib Diunggah', 'Silakan unggah file usulan dalam format PDF terlebih dahulu.');
        return;
    }
    if (!createForm.photo_file) {
        notify.warning('Foto Eksisting Wajib Diunggah', 'Silakan unggah foto kondisi eksisting lokasi terlebih dahulu.');
        return;
    }

    createForm.post('/admin/e-musrenbang/ajukan', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Usulan E-Musrenbang Berhasil Diajukan!',
                'Nomor tiket pelacakan telah diterbitkan dan masuk dalam daftar verifikasi.'
            );
            createForm.title = '';
            createForm.location_detail = '';
            createForm.volume_unit = '';
            createForm.description = '';
            createForm.pdf_file = null;
            createForm.photo_file = null;
            pdfFileName.value = null;
            photoPreview.value = null;
            if (pdfInputRef.value) pdfInputRef.value.value = '';
            if (photoInputRef.value) photoInputRef.value.value = '';
            activeTab.value = 'daftar';
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Mengajukan Usulan', Object.values(errors)[0] || 'Periksa kembali isian formulir usulan.');
        },
    });
};

// --- TAB 1: DAFTAR, DETAIL MODAL & VERIFIKASI BERJENJANG ---
const statusFilter = ref('all');
const districtFilter = ref('all');
const detailItem = ref<MusrenbangItem | null>(null);
const verifyingItem = ref<MusrenbangItem | null>(null);

const verifyForm = useForm({
    status: 'verifikasi_kecamatan',
    target_opd: '',
    verifier_notes: '',
});

const statusBadge = (st: string) => {
    switch (st) {
        case 'diakomodir':
            return { label: 'Diakomodir RKPD', cls: 'bg-emerald-50 text-[#024425] border-emerald-200' };
        case 'forum_opd':
            return { label: 'Forum OPD', cls: 'bg-amber-50 text-amber-900 border-amber-200' };
        case 'verifikasi_kecamatan':
            return { label: 'Lolos Kecamatan', cls: 'bg-sky-50 text-sky-900 border-sky-200' };
        case 'ditangguhkan':
            return { label: 'Ditangguhkan', cls: 'bg-rose-50 text-rose-800 border-rose-200' };
        default:
            return { label: 'Menunggu Verifikasi', cls: 'bg-slate-100 text-slate-700 border-slate-200' };
    }
};

const filteredProposals = computed(() =>
    props.proposals.filter((p) => {
        const mS = statusFilter.value === 'all' || p.status === statusFilter.value;
        const mD = districtFilter.value === 'all' || p.district_name === districtFilter.value;
        return mS && mD;
    })
);

const openVerify = (item: MusrenbangItem) => {
    detailItem.value = null;
    verifyingItem.value = item;
    verifyForm.status = isKecamatan.value && item.status === 'diajukan' ? 'verifikasi_kecamatan' : item.status;
    verifyForm.target_opd = item.target_opd;
    verifyForm.verifier_notes = item.verifier_notes ?? '';
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const submitVerify = () => {
    if (!verifyingItem.value || verifyForm.processing) return;
    verifyForm.put(`/admin/e-musrenbang/${verifyingItem.value.id}/verifikasi`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Verifikasi Disimpan', `Status tiket ${verifyingItem.value?.ticket_code} diperbarui.`);
            verifyingItem.value = null;
        },
    });
};

const deleteProposal = async (item: MusrenbangItem) => {
    const ok = await confirmAction({
        title: `Hapus Usulan ${item.ticket_code}?`,
        text: `"${item.title}" akan dihapus dari daftar E-Musrenbang.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/e-musrenbang/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Usulan Dihapus', `Tiket ${item.ticket_code} berhasil dihapus.`),
    });
};

// --- TAB 3 (SUPERADMIN ONLY): JADWAL PERIODE PENGAJUAN RKPD ---
const scheduleForm = useForm({
    show_musrenbang_submission: props.musrenbangWindow.manual_enabled,
    musrenbang_planning_year: props.musrenbangWindow.planning_year || 2027,
    musrenbang_open_at: props.musrenbangWindow.open_at ?? '',
    musrenbang_close_at: props.musrenbangWindow.close_at ?? '',
});

const submitSchedule = () => {
    if (scheduleForm.processing) return;
    scheduleForm.put('/admin/e-musrenbang/jadwal', {
        preserveScroll: true,
        onSuccess: () =>
            notify.success(
                'Jadwal RKPD Disimpan',
                'Periode buka/tutup pengajuan E-Musrenbang telah diperbarui.'
            ),
    });
};

const formatRupiah = (val: number) =>
    new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(val);
</script>

<template>
    <Head title="E-Musrenbang RKPD - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="E-Musrenbang RKPD" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header (Bersih: Hanya Label Status Pengajuan RKPD, tanpa label nama role) -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <div class="flex flex-wrap items-center gap-2 mb-1">
                        <span
                            :class="[
                                musrenbangWindow.is_open
                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                    : 'bg-rose-50 text-rose-800 border-rose-200',
                                'px-2.5 py-0.5 rounded-xs border text-[10px] font-extrabold uppercase',
                            ]"
                        >
                            {{ musrenbangWindow.is_open ? `Pengajuan RKPD ${musrenbangWindow.planning_year} DIBUKA` : 'Periode Pengajuan DITUTUP' }}
                        </span>
                    </div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Dashboard E-Musrenbang Berjenjang Kabupaten Pringsewu
                    </h2>
                </div>
                <a
                    href="/e-musrenbang"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <ClipboardList class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Portal Publik E-Musrenbang</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200 overflow-x-auto">
                <button
                    type="button"
                    :class="[
                        activeTab === 'daftar' ? 'border-[#024425] text-[#024425] bg-white' : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'daftar'"
                >
                    <ClipboardList class="w-4 h-4" />
                    <span>Daftar &amp; Verifikasi Usulan ({{ proposals.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'ajukan' ? 'border-[#024425] text-[#024425] bg-white' : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'ajukan'"
                >
                    <Send class="w-4 h-4" />
                    <span>Ajukan Usulan Baru</span>
                </button>
                <button
                    v-if="isSuperAdmin"
                    type="button"
                    :class="[
                        activeTab === 'jadwal' ? 'border-[#024425] text-[#024425] bg-white' : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold whitespace-nowrap cursor-pointer',
                    ]"
                    @click="activeTab = 'jadwal'"
                >
                    <CalendarClock class="w-4 h-4" />
                    <span>Jadwal Periode Pengajuan RKPD</span>
                </button>
            </div>

            <!-- TAB 1: DAFTAR & VERIFIKASI USULAN -->
            <div v-if="activeTab === 'daftar'" class="space-y-4">
                <!-- Panel Verifikasi -->
                <section v-if="verifyingItem && !isPekon" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 space-y-4">
                    <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                        <div>
                            <span class="text-[10px] font-mono font-extrabold text-[#006c3a]">{{ verifyingItem.ticket_code }}</span>
                            <h3 class="text-sm font-extrabold text-[#024425]">
                                {{ isKecamatan ? 'Review Tingkat Kecamatan' : 'Verifikasi & Penetapan BAPPERIDA' }}: {{ verifyingItem.title }}
                            </h3>
                        </div>
                        <button type="button" class="text-slate-500 hover:text-slate-800 cursor-pointer" @click="verifyingItem = null">
                            <X class="w-4 h-4" />
                        </button>
                    </div>
                    <div class="prose prose-xs max-w-none text-xs text-slate-700 leading-relaxed" v-html="verifyingItem.description" />

                    <form @submit.prevent="submitVerify" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Status Verifikasi</label>
                            <select v-model="verifyForm.status" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold">
                                <option value="diajukan">Menunggu Verifikasi</option>
                                <option value="verifikasi_kecamatan">Lolos Musrenbang Kecamatan</option>
                                <option v-if="isSuperAdmin" value="forum_opd">Pembahasan Forum OPD</option>
                                <option v-if="isSuperAdmin" value="diakomodir">Diakomodir dalam RKPD</option>
                                <option value="ditangguhkan">Ditangguhkan / Belum Prioritas</option>
                            </select>
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">OPD Tujuan / Pelaksana</label>
                            <input v-model="verifyForm.target_opd" type="text" placeholder="Dinas PUPR / Dinas Kesehatan..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Catatan Verifikator (Tampil pada Pelacakan Nomor Tiket)</label>
                            <input v-model="verifyForm.verifier_notes" type="text" placeholder="Catatan hasil verifikasi kecamatan / forum OPD..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs" />
                        </div>
                        <div class="md:col-span-2 flex justify-end">
                            <button type="submit" :disabled="verifyForm.processing" class="inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <CheckCircle2 class="w-3.5 h-3.5" />
                                <span>Simpan Hasil Verifikasi</span>
                            </button>
                        </div>
                    </form>
                </section>

                <!-- Tabel Daftar Usulan -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Daftar Usulan ({{ filteredProposals.length }})
                        </h3>
                        <div class="flex flex-wrap items-center gap-2">
                            <select v-if="isSuperAdmin" v-model="districtFilter" class="px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white text-[11px] font-semibold">
                                <option value="all">Semua 9 Kecamatan</option>
                                <option v-for="d in districts" :key="d.id" :value="d.name">Kec. {{ d.name }}</option>
                            </select>
                            <select v-model="statusFilter" class="px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white text-[11px] font-semibold">
                                <option value="all">Semua Status</option>
                                <option value="diajukan">Menunggu Verifikasi</option>
                                <option value="verifikasi_kecamatan">Lolos Kecamatan</option>
                                <option value="forum_opd">Forum OPD</option>
                                <option value="diakomodir">Diakomodir RKPD</option>
                                <option value="ditangguhkan">Ditangguhkan</option>
                            </select>
                        </div>
                    </div>

                    <ul v-if="filteredProposals.length > 0" class="divide-y divide-slate-100">
                        <li v-for="p in filteredProposals" :key="p.id" class="px-5 py-4 flex flex-col lg:flex-row lg:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-mono font-bold">{{ p.ticket_code }}</span>
                                    <span class="px-2 py-0.5 rounded-xs border text-[10px] font-bold" :class="statusBadge(p.status).cls">
                                        {{ statusBadge(p.status).label }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">{{ p.sector }}</span>
                                    <span class="text-[11px] text-slate-500 inline-flex items-center gap-1">
                                        <MapPin class="w-3 h-3 text-[#006c3a]" /> {{ p.village_name }}, Kec. {{ p.district_name }}
                                    </span>
                                    <span v-if="p.proposal_pdf_path" class="px-1.5 py-0.5 rounded-xs bg-rose-50 text-rose-700 border border-rose-200 text-[10px] font-bold inline-flex items-center gap-0.5">
                                        <FileText class="w-2.5 h-2.5" /> PDF
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">{{ p.title }}</h4>
                                <p class="text-[11px] text-slate-600">
                                    Pagu: <strong>{{ formatRupiah(p.estimated_budget) }}</strong> • OPD: {{ p.target_opd }}
                                </p>
                            </div>

                            <div class="flex flex-wrap items-center gap-1.5 shrink-0 self-end lg:self-center">
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1 px-3 py-1.5 rounded-xs border border-emerald-300 bg-emerald-50 hover:bg-emerald-100 text-[#024425] text-[11px] font-bold cursor-pointer transition-colors"
                                    @click="detailItem = p"
                                >
                                    <Eye class="w-3.5 h-3.5" />
                                    <span>Detail Usulan</span>
                                </button>
                                <button
                                    v-if="!isPekon"
                                    type="button"
                                    class="px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold cursor-pointer"
                                    @click="openVerify(p)"
                                >
                                    {{ isKecamatan ? 'Review Kecamatan' : 'Verifikasi / Proses' }}
                                </button>
                                <button
                                    v-if="isSuperAdmin || (isPekon && p.status === 'diajukan')"
                                    type="button"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                    @click="deleteProposal(p)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                    <div v-else class="p-8 text-center text-xs text-slate-500">
                        Belum ada usulan E-Musrenbang pada wilayah dan filter ini.
                    </div>
                </section>
            </div>

            <!-- TAB 2: FORMULIR AJUKAN USULAN BARU (2 KOLOM SEJAJAR & RAPIH) -->
            <div v-else-if="activeTab === 'ajukan'" class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                <div v-if="!musrenbangWindow.is_open && !isSuperAdmin" class="rounded-md bg-rose-50 border border-rose-200 p-6 text-center space-y-2">
                    <Lock class="w-7 h-7 text-rose-700 mx-auto" />
                    <h3 class="text-sm font-extrabold text-rose-900">Periode Pengajuan Usulan RKPD Sedang Ditutup</h3>
                    <p class="text-xs text-rose-700 max-w-md mx-auto">
                        Pengajuan usulan baru hanya dapat dilakukan selama jadwal periode Musrenbang dibuka oleh Super Admin BAPPERIDA Kabupaten Pringsewu.
                    </p>
                </div>

                <template v-else>
                    <div class="pb-3 border-b border-slate-100">
                        <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                            Formulir Resmi Pengajuan Berjenjang • RKPD {{ musrenbangWindow.planning_year }}
                        </span>
                        <h3 class="text-base font-extrabold text-[#024425]">
                            Ajukan Usulan Kegiatan Pembangunan Baru
                        </h3>
                    </div>

                    <form @submit.prevent="submitNewProposal" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun Perencanaan RKPD *</label>
                            <input
                                v-model.number="createForm.planning_year"
                                type="number"
                                :readonly="!isSuperAdmin"
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a] read-only:bg-slate-100"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Bidang Urusan / Kamus Usulan *</label>
                            <select v-model="createForm.sector" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="s in sectors" :key="s" :value="s">{{ s }}</option>
                            </select>
                        </div>

                        <!-- Kecamatan (Searchable Select dengan Pencarian di Dalam Dropdown) -->
                        <div ref="districtDropdownRef" class="relative">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kecamatan *</label>
                            <button
                                type="button"
                                :disabled="!isSuperAdmin"
                                :class="[
                                    !isSuperAdmin
                                        ? 'bg-slate-100 text-slate-600 cursor-not-allowed'
                                        : isDistrictDropdownOpen
                                          ? 'bg-white border-[#006c3a] ring-2 ring-[#006c3a]/15 cursor-pointer'
                                          : 'bg-white hover:border-slate-400 cursor-pointer',
                                    'w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold text-left flex items-center justify-between gap-2 transition-colors',
                                ]"
                                @click="toggleDistrictDropdown"
                            >
                                <span class="truncate text-slate-800">
                                    {{ createForm.district_name ? `Kecamatan ${createForm.district_name}` : '— Pilih Kecamatan —' }}
                                </span>
                                <ChevronDown
                                    :class="[
                                        'w-4 h-4 text-slate-400 shrink-0 transition-transform',
                                        isDistrictDropdownOpen ? 'rotate-180 text-[#006c3a]' : '',
                                    ]"
                                />
                            </button>

                            <div
                                v-if="isDistrictDropdownOpen && isSuperAdmin"
                                class="absolute z-40 mt-1 w-full rounded-md border border-slate-200 bg-white shadow-lg overflow-hidden"
                            >
                                <div class="p-2 border-b border-slate-100 bg-slate-50/70">
                                    <div class="relative">
                                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                                        <input
                                            ref="districtSearchInputRef"
                                            v-model="districtSearch"
                                            type="text"
                                            placeholder="Ketik nama kecamatan..."
                                            class="w-full pl-8 pr-3 py-1.5 rounded-xs border border-slate-200 bg-white text-xs outline-none focus:border-[#006c3a]"
                                        />
                                    </div>
                                </div>
                                <ul class="max-h-56 overflow-y-auto divide-y divide-slate-50 py-1">
                                    <li v-for="d in filteredDistrictOptions" :key="d.code">
                                        <button
                                            type="button"
                                            :class="[
                                                createForm.district_name === d.name
                                                    ? 'bg-emerald-50 text-[#024425] font-bold'
                                                    : 'text-slate-700 hover:bg-slate-50 font-medium',
                                                'w-full px-3 py-2 text-left text-xs flex items-center justify-between gap-2 cursor-pointer transition-colors',
                                            ]"
                                            @click="selectDistrict(d.name)"
                                        >
                                            <span>Kecamatan {{ d.name }}</span>
                                            <Check v-if="createForm.district_name === d.name" class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                        </button>
                                    </li>
                                    <li v-if="filteredDistrictOptions.length === 0" class="px-3 py-3 text-center text-[11px] text-slate-400">
                                        Kecamatan tidak ditemukan.
                                    </li>
                                </ul>
                            </div>
                        </div>

                        <!-- Pekon / Kelurahan (Searchable Select dengan Pencarian di Dalam Dropdown) -->
                        <div ref="villageDropdownRef" class="relative">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Pekon / Kelurahan * (Data Resmi Kemendagri)</label>
                            <button
                                type="button"
                                :disabled="isPekon"
                                :class="[
                                    isPekon
                                        ? 'bg-slate-100 text-slate-600 cursor-not-allowed'
                                        : isVillageDropdownOpen
                                          ? 'bg-white border-[#006c3a] ring-2 ring-[#006c3a]/15 cursor-pointer'
                                          : 'bg-white hover:border-slate-400 cursor-pointer',
                                    'w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold text-left flex items-center justify-between gap-2 transition-colors',
                                ]"
                                @click="toggleVillageDropdown"
                            >
                                <span :class="createForm.village_name ? 'text-slate-800' : 'text-slate-400'" class="truncate">
                                    {{ createForm.village_name || '— Pilih Pekon / Kelurahan —' }}
                                </span>
                                <ChevronDown
                                    :class="[
                                        'w-4 h-4 text-slate-400 shrink-0 transition-transform',
                                        isVillageDropdownOpen ? 'rotate-180 text-[#006c3a]' : '',
                                    ]"
                                />
                            </button>

                            <div
                                v-if="isVillageDropdownOpen && !isPekon"
                                class="absolute z-40 mt-1 w-full rounded-md border border-slate-200 bg-white shadow-lg overflow-hidden"
                            >
                                <div class="p-2 border-b border-slate-100 bg-slate-50/70">
                                    <div class="relative">
                                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                                        <input
                                            ref="villageSearchInputRef"
                                            v-model="villageSearch"
                                            type="text"
                                            placeholder="Ketik nama pekon / kelurahan..."
                                            class="w-full pl-8 pr-3 py-1.5 rounded-xs border border-slate-200 bg-white text-xs outline-none focus:border-[#006c3a]"
                                        />
                                    </div>
                                </div>
                                <ul class="max-h-56 overflow-y-auto divide-y divide-slate-50 py-1">
                                    <li v-for="v in filteredVillageOptions" :key="v.code">
                                        <button
                                            type="button"
                                            :class="[
                                                createForm.village_name === v.name
                                                    ? 'bg-emerald-50 text-[#024425] font-bold'
                                                    : 'text-slate-700 hover:bg-slate-50 font-medium',
                                                'w-full px-3 py-2 text-left text-xs flex items-center justify-between gap-2 cursor-pointer transition-colors',
                                            ]"
                                            @click="selectVillage(v.name)"
                                        >
                                            <span>{{ v.name }}</span>
                                            <Check v-if="createForm.village_name === v.name" class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                        </button>
                                    </li>
                                    <li v-if="filteredVillageOptions.length === 0" class="px-3 py-3 text-center text-[11px] text-slate-400">
                                        Pekon / Kelurahan tidak ditemukan.
                                    </li>
                                </ul>
                            </div>
                        </div>

                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Usulan Kegiatan Pembangunan *</label>
                            <input v-model="createForm.title" type="text" required placeholder="Contoh: Peningkatan Ruas Jalan Penghubung Dusun II – Dusun III..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <!-- Lokasi Spesifik + Titik Koordinat Peta Satelit -->
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Lokasi Spesifik (RT / RW / Dusun)</label>
                            <input v-model="createForm.location_detail" type="text" placeholder="RT 02 / RW 01 Dusun II..." class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div>
                            <div class="flex items-center justify-between mb-1">
                                <label class="block text-xs font-bold text-slate-700">Titik Koordinat Lokasi (Lat, Lng)</label>
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-red-50 hover:bg-red-100 border border-red-200 text-red-700 text-[10px] font-extrabold cursor-pointer transition-colors"
                                    @click="openSatelliteMapPicker"
                                >
                                    <Satellite class="w-3 h-3" />
                                    <span>Pilih di Peta Satelit</span>
                                </button>
                            </div>
                            <div class="grid grid-cols-2 gap-2">
                                <input
                                    v-model.number="createForm.latitude"
                                    type="number"
                                    step="0.000001"
                                    placeholder="-5.358500"
                                    class="w-full px-2.5 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]"
                                />
                                <input
                                    v-model.number="createForm.longitude"
                                    type="number"
                                    step="0.000001"
                                    placeholder="104.974400"
                                    class="w-full px-2.5 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]"
                                />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Volume &amp; Satuan</label>
                            <input v-model="createForm.volume_unit" type="text" placeholder="Contoh: 500 Meter / 2 Unit / 1 Paket" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <!-- Perkiraan Pagu Anggaran Format Rupiah -->
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Perkiraan Pagu Anggaran (Rp)</label>
                            <input
                                :value="formattedBudget"
                                type="text"
                                inputmode="numeric"
                                placeholder="Rp 250.000.000"
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono font-bold text-[#024425] outline-none focus:border-[#006c3a]"
                                @input="onBudgetInput"
                            />
                        </div>

                        <!-- Nomor WhatsApp / HP Angka Saja + Format HP Indonesia -->
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nomor WhatsApp / HP Penanggung Jawab</label>
                            <input
                                :value="phoneDisplay"
                                type="tel"
                                inputmode="numeric"
                                placeholder="0812-3456-7890"
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]"
                                @input="onPhoneInput"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama Penanggung Jawab / Pengusul</label>
                            <input v-model="createForm.proposer_name" type="text" placeholder="Nama lengkap penanggung jawab" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <!-- Uraian dengan Rich Text Editor Toolbar -->
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1.5">
                                Uraian Permasalahan, Urgensi &amp; Manfaat bagi Warga *
                            </label>
                            <RichTextEditor
                                v-model="createForm.description"
                                placeholder="Jelaskan kondisi eksisting, urgensi pembangunan, dan estimasi warga penerima manfaat..."
                                min-height="180px"
                            />
                        </div>

                        <!-- WAJIB 1: File Usulan Format PDF (di atas Foto Kondisi Eksisting) -->
                        <div class="md:col-span-2 flex flex-col sm:flex-row sm:items-center gap-3 p-3.5 rounded-sm bg-rose-50/40 border border-rose-200/80">
                            <div class="w-12 h-12 rounded-xs bg-rose-100 text-rose-700 flex items-center justify-center shrink-0">
                                <FileText class="w-6 h-6" />
                            </div>
                            <div class="space-y-1 flex-1 min-w-0">
                                <span class="block text-xs font-bold text-slate-800">
                                    Berkas Proposal / File Usulan (Wajib — Format PDF, Maks 10 MB) *
                                </span>
                                <p v-if="pdfFileName" class="text-[11px] font-semibold text-[#024425] truncate">
                                    File terpilih: {{ pdfFileName }}
                                </p>
                                <p v-else class="text-[11px] text-slate-500">
                                    Unggah surat pengantar / berita acara musyawarah &amp; RAB usulan dalam 1 file PDF.
                                </p>
                                <label
                                    for="admin_musrenbang_pdf"
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors"
                                >
                                    <Upload class="w-3.5 h-3.5" />
                                    <span>{{ pdfFileName ? 'Ganti File PDF' : 'Unggah File Usulan (PDF)' }}</span>
                                </label>
                                <input
                                    id="admin_musrenbang_pdf"
                                    ref="pdfInputRef"
                                    type="file"
                                    accept="application/pdf,.pdf"
                                    class="hidden"
                                    @change="onSelectPdf"
                                />
                            </div>
                        </div>

                        <!-- WAJIB 2: Foto Kondisi Eksisting Lokasi -->
                        <div class="md:col-span-2 flex flex-col sm:flex-row sm:items-center gap-3 p-3.5 rounded-sm bg-slate-50 border border-slate-200/80">
                            <div class="w-24 aspect-[16/10] rounded-xs border border-dashed border-slate-300 bg-white overflow-hidden flex items-center justify-center shrink-0">
                                <img v-if="photoPreview" :src="photoPreview" alt="Preview" class="w-full h-full object-cover" />
                                <ImageIcon v-else class="w-5 h-5 text-slate-400" />
                            </div>
                            <div class="space-y-1">
                                <span class="block text-xs font-bold text-slate-800">
                                    Foto Kondisi Eksisting Lokasi (Wajib — JPG/PNG/WebP, Maks 4 MB) *
                                </span>
                                <p class="text-[11px] text-slate-500">
                                    Wajib melampirkan dokumentasi foto kondisi lapangan terkini di titik lokasi usulan.
                                </p>
                                <label for="admin_musrenbang_photo" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors">
                                    <Upload class="w-3.5 h-3.5" />
                                    <span>{{ photoPreview ? 'Ganti Foto Lokasi' : 'Unggah Foto Lokasi' }}</span>
                                </label>
                                <input id="admin_musrenbang_photo" ref="photoInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectPhoto" />
                            </div>
                        </div>

                        <div class="md:col-span-2 flex justify-end pt-2 border-t border-slate-100">
                            <button type="submit" :disabled="createForm.processing" class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs sm:text-sm font-bold cursor-pointer">
                                <Loader2 v-if="createForm.processing" class="w-4 h-4 animate-spin" />
                                <Send v-else class="w-4 h-4" />
                                <span>Kirim Usulan E-Musrenbang</span>
                            </button>
                        </div>
                    </form>
                </template>
            </div>

            <!-- TAB 3 (SUPERADMIN ONLY): PENGATURAN JADWAL PERIODE PENGAJUAN RKPD -->
            <div v-else-if="activeTab === 'jadwal' && isSuperAdmin" class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6 space-y-5">
                <div class="pb-3 border-b border-slate-100">
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Kontrol Jadwal Resmi BAPPERIDA Pringsewu
                    </span>
                    <h3 class="text-base font-extrabold text-[#024425]">
                        Atur Jadwal Buka &amp; Tutup Periode Pengajuan E-Musrenbang RKPD
                    </h3>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Pengajuan usulan oleh Admin Pekon dan Admin Kecamatan hanya akan dibuka secara otomatis selama berada dalam rentang waktu di bawah ini dan saklar utama aktif.
                    </p>
                </div>

                <form @submit.prevent="submitSchedule" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tahun Perencanaan RKPD Aktif *</label>
                        <input v-model.number="scheduleForm.musrenbang_planning_year" type="number" min="2025" max="2045" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="flex items-end pb-2.5">
                        <label class="flex items-center gap-2.5 text-xs font-bold text-slate-800 cursor-pointer">
                            <input v-model="scheduleForm.show_musrenbang_submission" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Aktifkan Saklar Utama Pengajuan E-Musrenbang</span>
                        </label>
                    </div>

                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Waktu Mulai Dibuka (WIB — Opsional)</label>
                        <input v-model="scheduleForm.musrenbang_open_at" type="datetime-local" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Batas Akhir Ditutup (WIB — Opsional)</label>
                        <input v-model="scheduleForm.musrenbang_close_at" type="datetime-local" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2 flex justify-end pt-2 border-t border-slate-100">
                        <button type="submit" :disabled="scheduleForm.processing" class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="scheduleForm.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>Simpan Jadwal Periode RKPD</span>
                        </button>
                    </div>
                </form>
            </div>
        </div>

        <!-- MODAL DETAIL USULAN (FOTO + BACA PDF INLINE + UNDUH PDF + TOMBOL REVIEW KECAMATAN) -->
        <Teleport to="body">
            <div
                v-if="detailItem"
                class="fixed inset-0 z-[100] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="detailItem = null"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-4xl overflow-hidden flex flex-col max-h-[92vh]">
                    <div class="relative px-6 py-4 bg-[#024425] text-white overflow-hidden shrink-0">
                        <img src="/images/backgrounds/modal_header_tapis_gajah.jpg" alt="" class="absolute inset-0 w-full h-full object-cover opacity-25 pointer-events-none" aria-hidden="true" />
                        <div class="relative z-10 flex items-start justify-between gap-4">
                            <div class="space-y-1">
                                <span class="inline-block px-2 py-0.5 rounded-xs bg-white/20 text-[10px] font-mono font-extrabold">
                                    {{ detailItem.ticket_code }} • RKPD {{ detailItem.planning_year }}
                                </span>
                                <h3 class="text-base sm:text-lg font-extrabold leading-snug">{{ detailItem.title }}</h3>
                            </div>
                            <button type="button" class="p-1.5 rounded-sm bg-black/30 hover:bg-black/50 text-white cursor-pointer shrink-0" @click="detailItem = null">
                                <X class="w-4 h-4" />
                            </button>
                        </div>
                    </div>

                    <div class="p-5 sm:p-6 overflow-y-auto space-y-5">
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="px-2.5 py-1 rounded-xs border text-xs font-extrabold" :class="statusBadge(detailItem.status).cls">
                                {{ statusBadge(detailItem.status).label }}
                            </span>
                            <span class="px-2.5 py-1 rounded-xs bg-slate-100 text-slate-700 text-xs font-bold">{{ detailItem.sector }}</span>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Wilayah &amp; Lokasi</span>
                                <strong class="text-slate-900">{{ detailItem.village_name }}, Kec. {{ detailItem.district_name }}</strong>
                                <span v-if="detailItem.location_detail" class="block text-[11px] text-slate-500 mt-0.5">{{ detailItem.location_detail }}</span>
                                <a
                                    v-if="detailItem.latitude && detailItem.longitude"
                                    :href="`https://www.google.com/maps?q=${detailItem.latitude},${detailItem.longitude}`"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="inline-flex items-center gap-1 text-[11px] font-bold text-red-600 hover:underline mt-1"
                                >
                                    <MapPin class="w-3 h-3" />
                                    <span>{{ detailItem.latitude }}, {{ detailItem.longitude }}</span>
                                </a>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Estimasi Pagu &amp; Volume</span>
                                <strong class="text-[#024425] tabular-nums">{{ formatRupiah(detailItem.estimated_budget) }}</strong>
                                <span v-if="detailItem.volume_unit" class="block text-[11px] text-slate-500 mt-0.5">Volume: {{ detailItem.volume_unit }}</span>
                            </div>
                            <div class="rounded-sm bg-slate-50 border border-slate-200/80 p-3">
                                <span class="block text-[10px] font-bold uppercase text-slate-400">Pengusul &amp; OPD</span>
                                <strong class="text-slate-900 block">{{ detailItem.proposer_name }}</strong>
                                <span v-if="detailItem.proposer_phone" class="inline-flex items-center gap-1 text-[11px] text-slate-600">
                                    <Phone class="w-3 h-3 text-[#006c3a]" /> {{ formatIndoPhone(detailItem.proposer_phone) }}
                                </span>
                                <span class="flex items-center gap-1 text-[11px] text-[#024425] font-semibold mt-0.5">
                                    <Building2 class="w-3 h-3" /> {{ detailItem.target_opd }}
                                </span>
                            </div>
                        </div>

                        <!-- Uraian Rich Text -->
                        <div class="space-y-1.5">
                            <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Uraian Permasalahan, Urgensi &amp; Manfaat
                            </h4>
                            <div
                                class="prose prose-sm max-w-none text-xs sm:text-sm text-slate-700 leading-relaxed rounded-sm border border-slate-200/80 bg-white p-4"
                                v-html="detailItem.description"
                            />
                        </div>

                        <!-- Foto Kondisi Eksisting -->
                        <div v-if="detailItem.photo_path" class="space-y-1.5">
                            <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Dokumentasi Foto Kondisi Eksisting
                            </h4>
                            <img
                                :src="detailItem.photo_path"
                                :alt="detailItem.title"
                                class="w-full max-h-80 object-cover rounded-sm border border-slate-200"
                            />
                        </div>

                        <!-- Pembaca Berkas Usulan PDF Langsung di Halaman Web + Tombol Unduh -->
                        <div class="space-y-2">
                            <div class="flex flex-wrap items-center justify-between gap-2">
                                <h4 class="text-xs font-extrabold uppercase tracking-wider text-[#024425] inline-flex items-center gap-1.5">
                                    <FileText class="w-4 h-4 text-rose-600" />
                                    <span>Berkas Proposal / Usulan (PDF)</span>
                                </h4>
                                <a
                                    v-if="detailItem.proposal_pdf_path"
                                    :href="detailItem.proposal_pdf_path"
                                    download
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold transition-colors"
                                >
                                    <Download class="w-3.5 h-3.5" />
                                    <span>Unduh Berkas PDF</span>
                                </a>
                            </div>

                            <div v-if="detailItem.proposal_pdf_path" class="rounded-sm border border-slate-300 overflow-hidden bg-slate-100">
                                <iframe
                                    :src="detailItem.proposal_pdf_path"
                                    title="Pratinjau Berkas Usulan PDF"
                                    class="w-full h-[420px]"
                                />
                            </div>
                            <div v-else class="rounded-sm border border-dashed border-slate-300 bg-slate-50 p-4 text-center text-xs text-slate-500">
                                Berkas PDF belum dilampirkan pada usulan ini.
                            </div>
                        </div>

                        <div v-if="detailItem.verifier_notes" class="rounded-sm bg-emerald-50 border border-emerald-200 p-3.5 text-xs text-[#024425]">
                            <span class="block text-[10px] font-extrabold uppercase tracking-wider text-[#006c3a] mb-0.5">Catatan Verifikator</span>
                            <p class="leading-relaxed">{{ detailItem.verifier_notes }}</p>
                        </div>
                    </div>

                    <div class="px-6 py-3.5 bg-slate-50 border-t border-slate-200 flex flex-wrap items-center justify-between gap-2 shrink-0">
                        <button
                            type="button"
                            class="px-4 py-2 rounded-sm border border-slate-300 bg-white hover:bg-slate-100 text-slate-700 text-xs font-bold cursor-pointer"
                            @click="detailItem = null"
                        >
                            Tutup
                        </button>
                        <button
                            v-if="!isPekon"
                            type="button"
                            class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            @click="openVerify(detailItem)"
                        >
                            <CheckCircle2 class="w-3.5 h-3.5" />
                            <span>{{ isKecamatan ? 'Review Kecamatan' : 'Verifikasi / Proses Usulan' }}</span>
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>

        <!-- MODAL PICKER PETA SATELIT (PIN MERAH) -->
        <Teleport to="body">
            <div
                v-if="isMapModalOpen"
                class="fixed inset-0 z-[110] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-3 sm:p-6"
                @click.self="closeSatelliteMapPicker"
            >
                <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-3xl overflow-hidden flex flex-col">
                    <div class="px-5 py-3.5 bg-[#024425] text-white flex items-center justify-between">
                        <div class="flex items-center gap-2">
                            <Satellite class="w-4 h-4 text-emerald-300" />
                            <h3 class="text-sm font-extrabold">Pilih Titik Koordinat Lokasi (Peta Satelit)</h3>
                        </div>
                        <button type="button" class="p-1 rounded-xs bg-white/10 hover:bg-white/20 text-white cursor-pointer" @click="closeSatelliteMapPicker">
                            <X class="w-4 h-4" />
                        </button>
                    </div>

                    <div class="relative">
                        <div ref="mapPickerContainer" class="w-full h-[380px] sm:h-[420px] bg-slate-900" />
                        <!-- Legenda Pin Lokasi Merah -->
                        <div class="absolute bottom-3 left-3 z-[400] bg-white/95 backdrop-blur-xs rounded-sm border border-slate-200 shadow-md px-3 py-2 flex items-center gap-2 text-[11px] font-bold text-slate-800">
                            <span class="w-3.5 h-3.5 rounded-full bg-red-600 border-2 border-white shadow-xs shrink-0" />
                            <span>Titik Lokasi Usulan (Klik atau Geser Pin Merah)</span>
                        </div>
                    </div>

                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex flex-wrap items-center justify-between gap-3">
                        <div class="text-xs font-mono font-bold text-slate-700">
                            Lat: <span class="text-red-600">{{ tempLat }}</span>, Lng: <span class="text-red-600">{{ tempLng }}</span>
                        </div>
                        <div class="flex items-center gap-2">
                            <button type="button" class="px-4 py-2 rounded-sm border border-slate-300 bg-white text-xs font-bold text-slate-700 cursor-pointer" @click="closeSatelliteMapPicker">
                                Batal
                            </button>
                            <button type="button" class="inline-flex items-center gap-1.5 px-5 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer" @click="confirmPickedCoords">
                                <CheckCircle2 class="w-3.5 h-3.5" />
                                <span>Gunakan Titik Ini</span>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </Teleport>
    </AdminLayout>
</template>
