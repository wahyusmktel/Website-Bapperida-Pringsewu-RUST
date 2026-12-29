<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Globe,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
    Star,
    Handshake,
    Power,
} from 'lucide-vue-next';

interface SdgsGoalItem {
    id: string;
    goal_number: number;
    pillar: string;
    title: string;
    color_hex: string;
    target_percent: number;
    achieved_percent: number;
    indicators_count: number;
    indicators_achieved: number;
    data_year: number;
    summary: string;
    priority_programs: string | null;
    lead_opd: string;
    is_priority: boolean;
    is_active: boolean;
}

interface SdgsPartnershipItem {
    id: string;
    platform_type: string;
    partner_name: string;
    role_label: string;
    program_focus: string | null;
    description: string;
    accent_color: string;
    website_url: string | null;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    goals: SdgsGoalItem[];
    partnerships: SdgsPartnershipItem[];
    showSdgsCollaboration: boolean;
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'SDGs Daerah (17 Tujuan & Kemitraan)' },
];

const activeTab = ref<'goals' | 'partnerships'>('goals');
const pillarFilter = ref<string>('all');
const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const togglingCollab = ref(false);

const pillarOptions = [
    { value: 'sosial', label: 'Pilar Sosial' },
    { value: 'ekonomi', label: 'Pilar Ekonomi' },
    { value: 'lingkungan', label: 'Pilar Lingkungan' },
    { value: 'hukum', label: 'Pilar Hukum & Tata Kelola' },
];

const pillarLabel = (p: string) => pillarOptions.find((o) => o.value === p)?.label ?? p;

const filteredGoals = computed(() => {
    if (pillarFilter.value === 'all') return props.goals;
    return props.goals.filter((g) => g.pillar === pillarFilter.value);
});

const form = useForm({
    goal_number: 1,
    pillar: 'sosial',
    title: '',
    color_hex: '#E5243B',
    target_percent: 90.0,
    achieved_percent: 80.0,
    indicators_count: 8,
    indicators_achieved: 6,
    data_year: 2025,
    summary: '',
    priority_programs: '',
    lead_opd: '',
    is_priority: false,
    is_active: true,
});

const startEdit = (g: SdgsGoalItem) => {
    editingId.value = g.id;
    form.goal_number = g.goal_number;
    form.pillar = g.pillar;
    form.title = g.title;
    form.color_hex = g.color_hex;
    form.target_percent = g.target_percent;
    form.achieved_percent = g.achieved_percent;
    form.indicators_count = g.indicators_count;
    form.indicators_achieved = g.indicators_achieved;
    form.data_year = g.data_year;
    form.summary = g.summary;
    form.priority_programs = g.priority_programs ?? '';
    form.lead_opd = g.lead_opd;
    form.is_priority = g.is_priority;
    form.is_active = g.is_active;
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.goal_number = 1;
    form.pillar = 'sosial';
    form.color_hex = '#024425';
    form.target_percent = 90.0;
    form.achieved_percent = 80.0;
    form.indicators_count = 8;
    form.indicators_achieved = 6;
    form.data_year = 2025;
    form.is_active = true;
    form.clearErrors();
};

const submitForm = () => {
    if (form.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Capaian SDGs Diperbarui' : 'Tujuan SDGs Ditambahkan',
                'Data RAD TPB/SDGs berhasil disimpan ke MariaDB.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir SDGs.');
        },
    };
    if (editingId.value) {
        form.put(`/admin/sdgs-daerah/${editingId.value}`, opts);
    } else {
        form.post('/admin/sdgs-daerah', opts);
    }
};

const handleToggle = (g: SdgsGoalItem) => {
    if (togglingId.value) return;
    togglingId.value = g.id;
    router.patch(
        `/admin/sdgs-daerah/${g.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `Tujuan #${g.goal_number} "${g.title}" diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (g: SdgsGoalItem) => {
    const ok = await confirmAction({
        title: 'Hapus Data Tujuan SDGs?',
        text: `Tujuan #${g.goal_number} "${g.title}" akan dihapus (soft-delete) dari halaman publik SDGs Daerah.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/sdgs-daerah/${g.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `Tujuan #${g.goal_number} berhasil dihapus.`);
            if (editingId.value === g.id) cancelEdit();
        },
    });
};

// --- TAB 2: KEMITRAAN SDGs & TOGGLE PROGRAM KOLABORASI ---
const editingPartnerId = ref<string | null>(null);
const togglingPartnerId = ref<string | null>(null);
const platformFilter = ref<string>('all');

const platformOptions = [
    { value: 'pemerintah', label: 'Pemerintah & OPD', defaultColor: '#024425' },
    { value: 'akademisi', label: 'Akademisi & Perguruan Tinggi', defaultColor: '#0369a1' },
    { value: 'usaha_csr', label: 'Pelaku Usaha, Filantropi & CSR', defaultColor: '#b45309' },
    { value: 'masyarakat', label: 'Masyarakat, Pekon & Media', defaultColor: '#006c3a' },
];

const platformLabel = (p: string) => platformOptions.find((o) => o.value === p)?.label ?? p;

const filteredPartnerships = computed(() => {
    const list = props.partnerships ?? [];
    if (platformFilter.value === 'all') return list;
    return list.filter((p) => p.platform_type === platformFilter.value);
});

const partnerForm = useForm({
    platform_type: 'usaha_csr',
    partner_name: '',
    role_label: '',
    program_focus: '',
    description: '',
    accent_color: '#b45309',
    website_url: '',
    sort_order: 7,
    is_active: true,
});

const onPlatformChange = () => {
    const found = platformOptions.find((o) => o.value === partnerForm.platform_type);
    if (found && !editingPartnerId.value) {
        partnerForm.accent_color = found.defaultColor;
    }
};

const startEditPartner = (p: SdgsPartnershipItem) => {
    editingPartnerId.value = p.id;
    partnerForm.platform_type = p.platform_type;
    partnerForm.partner_name = p.partner_name;
    partnerForm.role_label = p.role_label;
    partnerForm.program_focus = p.program_focus ?? '';
    partnerForm.description = p.description;
    partnerForm.accent_color = p.accent_color || '#024425';
    partnerForm.website_url = p.website_url ?? '';
    partnerForm.sort_order = p.sort_order;
    partnerForm.is_active = p.is_active;
    partnerForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditPartner = () => {
    editingPartnerId.value = null;
    partnerForm.reset();
    partnerForm.platform_type = 'usaha_csr';
    partnerForm.accent_color = '#b45309';
    partnerForm.sort_order = (props.partnerships?.length ?? 0) + 1;
    partnerForm.is_active = true;
    partnerForm.clearErrors();
};

const submitPartner = () => {
    if (partnerForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingPartnerId.value ? 'Mitra SDGs Diperbarui' : 'Mitra SDGs Ditambahkan',
                'Data kemitraan multi-pihak SDGs berhasil disimpan.'
            );
            cancelEditPartner();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir mitra.');
        },
    };
    if (editingPartnerId.value) {
        partnerForm.put(`/admin/sdgs-daerah/kemitraan/${editingPartnerId.value}`, opts);
    } else {
        partnerForm.post('/admin/sdgs-daerah/kemitraan', opts);
    }
};

const togglePartner = (p: SdgsPartnershipItem) => {
    if (togglingPartnerId.value) return;
    togglingPartnerId.value = p.id;
    router.patch(
        `/admin/sdgs-daerah/kemitraan/${p.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Mitra Diperbarui', `"${p.partner_name}" diperbarui.`),
            onFinish: () => {
                togglingPartnerId.value = null;
            },
        }
    );
};

const deletePartner = async (p: SdgsPartnershipItem) => {
    const ok = await confirmAction({
        title: 'Hapus Mitra Kemitraan SDGs?',
        text: `"${p.partner_name}" akan dihapus dari daftar Kemitraan SDGs publik.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/sdgs-daerah/kemitraan/${p.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Mitra Dihapus', `"${p.partner_name}" berhasil dihapus.`);
            if (editingPartnerId.value === p.id) cancelEditPartner();
        },
    });
};

const toggleCollaborationCta = () => {
    if (togglingCollab.value) return;
    togglingCollab.value = true;
    router.patch(
        '/admin/sdgs-daerah/kolaborasi/toggle',
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.success(
                    'Pengaturan Kolaborasi Diperbarui',
                    props.showSdgsCollaboration
                        ? 'Kotak ajakan kolaborasi & tombol Hubungi Tim SDGs kini ditampilkan.'
                        : 'Kotak ajakan kolaborasi & tombol Hubungi Tim SDGs disembunyikan.'
                );
            },
            onFinish: () => {
                togglingCollab.value = false;
            },
        }
    );
};
</script>

<template>
    <Head title="SDGs Daerah - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="SDGs Daerah" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan SDGs Daerah (17 Tujuan Pembangunan Berkelanjutan)
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Perbarui persentase capaian, target RAD, jumlah indikator, fokus prioritas, dan program aksi OPD Kabupaten Pringsewu.
                    </p>
                </div>
                <a
                    href="/sdgs-daerah"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Globe class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'goals'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'goals'"
                >
                    <Globe class="w-4 h-4" />
                    <span>17 Tujuan SDGs ({{ goals.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'partnerships'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500 hover:text-slate-800',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'partnerships'"
                >
                    <Handshake class="w-4 h-4" />
                    <span>Kemitraan SDGs ({{ partnerships.length }})</span>
                </button>
            </div>

            <!-- TAB 1: 17 TUJUAN SDGs -->
            <div v-if="activeTab === 'goals'" class="space-y-6">
            <!-- Form Tambah / Ubah Tujuan SDGs -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? `Ubah Tujuan SDGs #${form.goal_number}` : 'Tambah / Input Tujuan SDGs' }}</span>
                    </h3>
                    <button
                        v-if="editingId"
                        type="button"
                        class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                        @click="cancelEdit"
                    >
                        <X class="w-3.5 h-3.5 inline" /> Batal
                    </button>
                </div>

                <form @submit.prevent="submitForm" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nomor (1–17) *</label>
                        <input
                            v-model.number="form.goal_number"
                            type="number"
                            min="1"
                            max="17"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-3">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Pilar Pembangunan *</label>
                        <select
                            v-model="form.pillar"
                            class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                        >
                            <option v-for="p in pillarOptions" :key="p.value" :value="p.value">{{ p.label }}</option>
                        </select>
                    </div>
                    <div class="md:col-span-5">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Tujuan SDGs *</label>
                        <input
                            v-model="form.title"
                            type="text"
                            required
                            placeholder="Contoh: Tanpa Kemiskinan"
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Warna Resmi</label>
                        <div class="flex items-center gap-2">
                            <input v-model="form.color_hex" type="color" class="h-8 w-10 rounded-xs border border-slate-300 cursor-pointer" />
                            <input v-model="form.color_hex" type="text" class="w-full px-2 py-1.5 rounded-md border border-slate-300 text-[11px] font-mono outline-none" />
                        </div>
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Realisasi (%)</label>
                        <input
                            v-model.number="form.achieved_percent"
                            type="number"
                            step="0.1"
                            min="0"
                            max="100"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Target RAD (%)</label>
                        <input
                            v-model.number="form.target_percent"
                            type="number"
                            step="0.1"
                            min="0"
                            max="100"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Indikator Tercapai</label>
                        <input
                            v-model.number="form.indicators_achieved"
                            type="number"
                            min="0"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Total Indikator</label>
                        <input
                            v-model.number="form.indicators_count"
                            type="number"
                            min="0"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tahun Data</label>
                        <input
                            v-model.number="form.data_year"
                            type="number"
                            min="2015"
                            max="2045"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                        />
                    </div>
                    <div class="md:col-span-2 flex items-end pb-2">
                        <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input v-model="form.is_priority" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Fokus Prioritas</span>
                        </label>
                    </div>

                    <div class="md:col-span-12">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Perangkat Daerah Pengampu</label>
                        <input
                            v-model="form.lead_opd"
                            type="text"
                            placeholder="Contoh: Dinas Sosial, BAPPERIDA, Dinas PMD"
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>

                    <div class="md:col-span-12">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Ringkasan Capaian Daerah *</label>
                        <textarea
                            v-model="form.summary"
                            rows="2"
                            required
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>

                    <div class="md:col-span-12">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Program Aksi &amp; Intervensi (pisahkan dengan titik koma `;`)</label>
                        <textarea
                            v-model="form.priority_programs"
                            rows="2"
                            placeholder="Program 1; Program 2; Program 3..."
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>

                    <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                        <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Tampilkan di halaman publik /sdgs-daerah</span>
                        </label>
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan' : 'Tambah Tujuan SDGs' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar 17 Tujuan SDGs -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Tujuan SDGs ({{ filteredGoals.length }})
                    </h3>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <button
                            type="button"
                            :class="[
                                pillarFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="pillarFilter = 'all'"
                        >
                            Semua ({{ goals.length }})
                        </button>
                        <button
                            v-for="p in pillarOptions"
                            :key="`tab-${p.value}`"
                            type="button"
                            :class="[
                                pillarFilter === p.value ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer',
                            ]"
                            @click="pillarFilter = p.value"
                        >
                            {{ p.label }}
                        </button>
                    </div>
                </div>

                <ul class="divide-y divide-slate-100">
                    <li
                        v-for="g in filteredGoals"
                        :key="g.id"
                        class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70"
                    >
                        <div class="flex items-start gap-3 min-w-0">
                            <span
                                class="w-9 h-9 rounded-sm text-white text-sm font-black flex items-center justify-center shrink-0 tabular-nums"
                                :style="{ backgroundColor: g.color_hex }"
                            >
                                {{ g.goal_number }}
                            </span>
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold uppercase">
                                        {{ pillarLabel(g.pillar) }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[10px] font-extrabold tabular-nums">
                                        Realisasi {{ g.achieved_percent }}% / Target {{ g.target_percent }}%
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-600 text-[10px] font-bold tabular-nums">
                                        {{ g.indicators_achieved }}/{{ g.indicators_count }} Indikator
                                    </span>
                                    <span
                                        v-if="g.is_priority"
                                        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-xs bg-amber-50 text-amber-800 border border-amber-200 text-[10px] font-bold"
                                    >
                                        <Star class="w-2.5 h-2.5" /> Prioritas
                                    </span>
                                    <span
                                        :class="[
                                            g.is_active
                                                ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                : 'bg-slate-100 text-slate-500 border-slate-200',
                                            'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                        ]"
                                    >
                                        <CheckCircle2 v-if="g.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ g.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ g.title }}</h4>
                                <p class="text-[11px] text-slate-500 line-clamp-1">{{ g.lead_opd }} — {{ g.summary }}</p>
                            </div>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button
                                type="button"
                                :disabled="togglingId === g.id"
                                class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                @click="handleToggle(g)"
                            >
                                {{ g.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                            </button>
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                @click="startEdit(g)"
                            >
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                @click="handleDelete(g)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
            </div>

            <!-- TAB 2: KEMITRAAN SDGs & TOGGLE KOLABORASI -->
            <div v-else class="space-y-6">
                <!-- Pengaturan Aktif / Nonaktif Program Kolaborasi CTA -->
                <section class="bg-white rounded-md border border-emerald-200/90 shadow-2xs p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                    <div class="space-y-1">
                        <div class="flex items-center gap-2">
                            <span class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Program Kolaborasi &amp; Tombol "Hubungi Tim SDGs"
                            </span>
                            <span
                                :class="[
                                    showSdgsCollaboration
                                        ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                        : 'bg-slate-100 text-slate-600 border-slate-200',
                                    'px-2 py-0.5 rounded-xs border text-[10px] font-extrabold uppercase',
                                ]"
                            >
                                {{ showSdgsCollaboration ? 'Aktif (Tampil di Publik)' : 'Nonaktif (Disembunyikan)' }}
                            </span>
                        </div>
                        <p class="text-xs text-slate-600 leading-relaxed">
                            Jika dinonaktifkan, bagian <strong>"Ingin Berkolaborasi dalam Program RAD SDGs / Forum TJSLP Pringsewu?"</strong> beserta tombol <strong>Hubungi Tim SDGs</strong> tidak akan ditampilkan di halaman publik <code>/sdgs-daerah</code>.
                        </p>
                    </div>
                    <button
                        type="button"
                        :disabled="togglingCollab"
                        :class="[
                            showSdgsCollaboration
                                ? 'bg-rose-50 hover:bg-rose-600 text-rose-700 hover:text-white border-rose-200'
                                : 'bg-[#024425] hover:bg-[#006c3a] text-white border-[#024425]',
                            'inline-flex items-center gap-2 px-4 py-2.5 rounded-md border text-xs font-bold shrink-0 self-start sm:self-center cursor-pointer transition-colors',
                        ]"
                        @click="toggleCollaborationCta"
                    >
                        <Loader2 v-if="togglingCollab" class="w-3.5 h-3.5 animate-spin" />
                        <Power v-else class="w-3.5 h-3.5" />
                        <span>{{ showSdgsCollaboration ? 'Nonaktifkan Kolaborasi' : 'Aktifkan Kolaborasi' }}</span>
                    </button>
                </section>

                <!-- Form Tambah / Ubah Platform & Mitra Konkret SDGs -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingPartnerId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingPartnerId ? 'Ubah Platform / Mitra Kemitraan SDGs' : 'Tambah Platform atau Mitra Konkret Baru' }}</span>
                        </h3>
                        <button
                            v-if="editingPartnerId"
                            type="button"
                            class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="cancelEditPartner"
                        >
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitPartner" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kategori 4 Platform *</label>
                            <select
                                v-model="partnerForm.platform_type"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]"
                                @change="onPlatformChange"
                            >
                                <option v-for="p in platformOptions" :key="p.value" :value="p.value">{{ p.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Nama Platform / Lembaga Mitra *</label>
                            <input
                                v-model="partnerForm.partner_name"
                                type="text"
                                required
                                placeholder="Contoh: Universitas Muhammadiyah Pringsewu / CSR Bank Lampung"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Warna Aksen</label>
                            <div class="flex items-center gap-2">
                                <input v-model="partnerForm.accent_color" type="color" class="h-8 w-10 rounded-xs border border-slate-300 cursor-pointer" />
                                <input v-model="partnerForm.accent_color" type="text" class="w-full px-2 py-1.5 rounded-md border border-slate-300 text-[11px] font-mono outline-none" />
                            </div>
                        </div>

                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Peran / Label Singkat</label>
                            <input
                                v-model="partnerForm.role_label"
                                type="text"
                                placeholder="Contoh: Mitra Riset & KKN Tematik / Kolaborasi CSR"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-5">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Fokus Program Kolaborasi</label>
                            <input
                                v-model="partnerForm.program_focus"
                                type="text"
                                placeholder="Contoh: Bedah RTLH, sanitasi layak & pemberdayaan UMKM"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                            <input
                                v-model.number="partnerForm.sort_order"
                                type="number"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi Kemitraan *</label>
                            <textarea
                                v-model="partnerForm.description"
                                rows="2"
                                required
                                placeholder="Jelaskan bentuk kolaborasi dan kontribusinya terhadap pencapaian SDGs Kabupaten Pringsewu..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>

                        <div class="md:col-span-8">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tautan Website Mitra (Opsional)</label>
                            <input
                                v-model="partnerForm.website_url"
                                type="url"
                                placeholder="https://..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                            />
                        </div>
                        <div class="md:col-span-4 flex items-end justify-between gap-3">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer pb-2">
                                <input v-model="partnerForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Aktif</span>
                            </label>
                            <button
                                type="submit"
                                :disabled="partnerForm.processing"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                            >
                                <Loader2 v-if="partnerForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingPartnerId ? 'Simpan Perubahan' : 'Tambah Mitra' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <!-- Daftar Platform & Mitra Kemitraan SDGs -->
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Daftar Platform &amp; Mitra Kemitraan ({{ filteredPartnerships.length }})
                        </h3>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button
                                type="button"
                                :class="[
                                    platformFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                    'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer',
                                ]"
                                @click="platformFilter = 'all'"
                            >
                                Semua ({{ partnerships.length }})
                            </button>
                            <button
                                v-for="p in platformOptions"
                                :key="`pf-${p.value}`"
                                type="button"
                                :class="[
                                    platformFilter === p.value ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
                                    'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer',
                                ]"
                                @click="platformFilter = p.value"
                            >
                                {{ p.label }}
                            </button>
                        </div>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li
                            v-for="p in filteredPartnerships"
                            :key="p.id"
                            class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70"
                        >
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span
                                        class="px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase"
                                        :style="{ backgroundColor: p.accent_color || '#024425' }"
                                    >
                                        {{ platformLabel(p.platform_type) }}
                                    </span>
                                    <span v-if="p.role_label" class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                        {{ p.role_label }}
                                    </span>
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
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ p.partner_name }}</h4>
                                <p class="text-[11px] text-slate-500 line-clamp-1">{{ p.description }}</p>
                            </div>

                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button
                                    type="button"
                                    :disabled="togglingPartnerId === p.id"
                                    class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                    @click="togglePartner(p)"
                                >
                                    {{ p.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button
                                    type="button"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                    @click="startEditPartner(p)"
                                >
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                    @click="deletePartner(p)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </section>
            </div>
        </div>
    </AdminLayout>
</template>
