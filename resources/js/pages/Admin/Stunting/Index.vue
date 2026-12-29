<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    HeartPulse,
    TrendingDown,
    Layers,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
} from 'lucide-vue-next';

interface StuntingTrendItem {
    id: string;
    year: number;
    ssgi_rate: number;
    eppgbm_rate: number;
    target_rate: number;
    lokus_villages_count: number;
    notes: string | null;
}

interface StuntingActionItem {
    id: string;
    category: string;
    step_number: number;
    title: string;
    district_name: string | null;
    target_label: string | null;
    progress_percent: number;
    lead_opd: string;
    description: string;
    is_active: boolean;
}

interface GisDistrictItem {
    id: string;
    name: string;
}

interface Props {
    trends: StuntingTrendItem[];
    actions: StuntingActionItem[];
    districts: GisDistrictItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Percepatan Penurunan Stunting' },
];

const activeTab = ref<'trends' | 'actions'>('trends');

// --- TAB 1: TREN PREVALENSI TAHUNAN ---
const editingTrendId = ref<string | null>(null);
const trendForm = useForm({
    year: 2026,
    ssgi_rate: 10.5,
    eppgbm_rate: 3.8,
    target_rate: 12.0,
    lokus_villages_count: 10,
    notes: '',
});

const startEditTrend = (t: StuntingTrendItem) => {
    editingTrendId.value = t.id;
    trendForm.year = t.year;
    trendForm.ssgi_rate = t.ssgi_rate;
    trendForm.eppgbm_rate = t.eppgbm_rate;
    trendForm.target_rate = t.target_rate;
    trendForm.lokus_villages_count = t.lokus_villages_count;
    trendForm.notes = t.notes ?? '';
    trendForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditTrend = () => {
    editingTrendId.value = null;
    trendForm.reset();
    trendForm.year = 2026;
    trendForm.ssgi_rate = 10.5;
    trendForm.eppgbm_rate = 3.8;
    trendForm.target_rate = 12.0;
    trendForm.lokus_villages_count = 10;
    trendForm.clearErrors();
};

const submitTrend = () => {
    if (trendForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingTrendId.value ? 'Tren Stunting Diperbarui' : 'Tren Stunting Ditambahkan',
                'Data prevalensi tahunan berhasil disimpan ke MariaDB.'
            );
            cancelEditTrend();
        },
        onError: () => notify.error('Gagal Menyimpan', 'Periksa kembali angka prevalensi & tahun.'),
    };
    if (editingTrendId.value) {
        trendForm.put(`/admin/stunting/tren/${editingTrendId.value}`, opts);
    } else {
        trendForm.post('/admin/stunting/tren', opts);
    }
};

const deleteTrend = async (t: StuntingTrendItem) => {
    const ok = await confirmAction({
        title: `Hapus Data Stunting Tahun ${t.year}?`,
        text: 'Data tahun ini akan dihapus dari grafik tren stunting publik.',
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/stunting/tren/${t.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `Tren stunting tahun ${t.year} berhasil dihapus.`);
            if (editingTrendId.value === t.id) cancelEditTrend();
        },
    });
};

// --- TAB 2: 8 AKSI KONVERGENSI, INTERVENSI & LOKUS PEKON ---
const editingActionId = ref<string | null>(null);
const togglingActionId = ref<string | null>(null);
const categoryFilter = ref<string>('all');

const categoryOptions = [
    { value: 'aksi_konvergensi', label: '8 Aksi Konvergensi' },
    { value: 'gizi_spesifik', label: 'Intervensi Gizi Spesifik' },
    { value: 'gizi_sensitif', label: 'Intervensi Gizi Sensitif' },
    { value: 'lokus_pekon', label: 'Lokus Pekon Prioritas' },
];

const categoryLabel = (c: string) => categoryOptions.find((o) => o.value === c)?.label ?? c;

const filteredActions = computed(() => {
    if (categoryFilter.value === 'all') return props.actions;
    return props.actions.filter((a) => a.category === categoryFilter.value);
});

const actionForm = useForm({
    category: 'aksi_konvergensi',
    step_number: 1,
    title: '',
    district_name: '',
    target_label: '',
    progress_percent: 90.0,
    lead_opd: '',
    description: '',
    is_active: true,
});

const startEditAction = (a: StuntingActionItem) => {
    editingActionId.value = a.id;
    actionForm.category = a.category;
    actionForm.step_number = a.step_number;
    actionForm.title = a.title;
    actionForm.district_name = a.district_name ?? '';
    actionForm.target_label = a.target_label ?? '';
    actionForm.progress_percent = a.progress_percent;
    actionForm.lead_opd = a.lead_opd;
    actionForm.description = a.description;
    actionForm.is_active = a.is_active;
    actionForm.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEditAction = () => {
    editingActionId.value = null;
    actionForm.reset();
    actionForm.category = 'aksi_konvergensi';
    actionForm.step_number = 1;
    actionForm.progress_percent = 90.0;
    actionForm.is_active = true;
    actionForm.clearErrors();
};

const submitAction = () => {
    if (actionForm.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingActionId.value ? 'Program Stunting Diperbarui' : 'Program Stunting Ditambahkan',
                'Data aksi konvergensi / intervensi berhasil disimpan.'
            );
            cancelEditAction();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali isian formulir.');
        },
    };
    if (editingActionId.value) {
        actionForm.put(`/admin/stunting/aksi/${editingActionId.value}`, opts);
    } else {
        actionForm.post('/admin/stunting/aksi', opts);
    }
};

const toggleAction = (a: StuntingActionItem) => {
    if (togglingActionId.value) return;
    togglingActionId.value = a.id;
    router.patch(
        `/admin/stunting/aksi/${a.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `"${a.title}" diperbarui.`),
            onFinish: () => {
                togglingActionId.value = null;
            },
        }
    );
};

const deleteAction = async (a: StuntingActionItem) => {
    const ok = await confirmAction({
        title: 'Hapus Program / Lokus Stunting?',
        text: `"${a.title}" akan dihapus dari halaman publik Percepatan Penurunan Stunting.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/stunting/aksi/${a.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', `"${a.title}" berhasil dihapus.`);
            if (editingActionId.value === a.id) cancelEditAction();
        },
    });
};
</script>

<template>
    <Head title="Percepatan Penurunan Stunting - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Percepatan Penurunan Stunting" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Data Konvergensi Stunting Kabupaten Pringsewu
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Kelola tren prevalensi SSGI/SKI &amp; e-PPGBM, 8 Aksi Konvergensi, intervensi gizi spesifik/sensitif, serta lokus pekon prioritas.
                    </p>
                </div>
                <a
                    href="/stunting"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <HeartPulse class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Tabs -->
            <div class="flex items-center gap-2 border-b border-slate-200">
                <button
                    type="button"
                    :class="[
                        activeTab === 'trends'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'trends'"
                >
                    <TrendingDown class="w-4 h-4" />
                    <span>Tren Prevalensi Tahunan ({{ trends.length }})</span>
                </button>
                <button
                    type="button"
                    :class="[
                        activeTab === 'actions'
                            ? 'border-[#024425] text-[#024425] bg-white'
                            : 'border-transparent text-slate-500',
                        'inline-flex items-center gap-2 px-4 py-2.5 border-b-2 text-xs font-bold cursor-pointer',
                    ]"
                    @click="activeTab = 'actions'"
                >
                    <Layers class="w-4 h-4" />
                    <span>8 Aksi, Intervensi &amp; Lokus Pekon ({{ actions.length }})</span>
                </button>
            </div>

            <!-- TAB 1: TREN PREVALENSI -->
            <div v-if="activeTab === 'trends'" class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingTrendId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingTrendId ? `Ubah Data Tren Tahun ${trendForm.year}` : 'Tambah Data Tren Prevalensi Tahunan' }}</span>
                        </h3>
                        <button v-if="editingTrendId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEditTrend">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitTrend" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Tahun *</label>
                            <input v-model.number="trendForm.year" type="number" min="2015" max="2045" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">SSGI / SKI (%)</label>
                            <input v-model.number="trendForm.ssgi_rate" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">e-PPGBM (%)</label>
                            <input v-model.number="trendForm.eppgbm_rate" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Target Daerah (%)</label>
                            <input v-model.number="trendForm.target_rate" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Jumlah Pekon Lokus</label>
                            <input v-model.number="trendForm.lokus_villages_count" type="number" min="0" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-9">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Keterangan / Sumber Survei</label>
                            <input v-model="trendForm.notes" type="text" placeholder="Contoh: Survei Kesehatan Indonesia (SKI) / e-PPGBM" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-3 flex items-end justify-end">
                            <button type="submit" :disabled="trendForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="trendForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingTrendId ? 'Simpan Perubahan' : 'Tambah Tahun' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="overflow-x-auto">
                        <table class="w-full text-left border-collapse">
                            <thead>
                                <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                    <th class="px-4 py-3">Tahun</th>
                                    <th class="px-4 py-3 text-right">SSGI / SKI</th>
                                    <th class="px-4 py-3 text-right">e-PPGBM</th>
                                    <th class="px-4 py-3 text-right">Target</th>
                                    <th class="px-4 py-3 text-center">Lokus</th>
                                    <th class="px-4 py-3">Sumber / Catatan</th>
                                    <th class="px-4 py-3 text-right">Aksi</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100 text-xs">
                                <tr v-for="t in trends" :key="t.id" class="hover:bg-slate-50/70">
                                    <td class="px-4 py-3 font-extrabold text-[#024425] tabular-nums">{{ t.year }}</td>
                                    <td class="px-4 py-3 text-right font-extrabold text-slate-900 tabular-nums">{{ t.ssgi_rate }}%</td>
                                    <td class="px-4 py-3 text-right font-bold text-[#0369a1] tabular-nums">{{ t.eppgbm_rate }}%</td>
                                    <td class="px-4 py-3 text-right font-bold text-amber-700 tabular-nums">{{ t.target_rate }}%</td>
                                    <td class="px-4 py-3 text-center tabular-nums">{{ t.lokus_villages_count }} Pekon</td>
                                    <td class="px-4 py-3 text-[11px] text-slate-500">{{ t.notes || '—' }}</td>
                                    <td class="px-4 py-3 text-right whitespace-nowrap">
                                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] mr-1 cursor-pointer" @click="startEditTrend(t)">
                                            <Pencil class="w-3.5 h-3.5" />
                                        </button>
                                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteTrend(t)">
                                            <Trash2 class="w-3.5 h-3.5" />
                                        </button>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>
            </div>

            <!-- TAB 2: 8 AKSI KONVERGENSI, INTERVENSI & LOKUS PEKON -->
            <div v-else class="space-y-6">
                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                    <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingActionId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingActionId ? 'Ubah Program / Aksi Stunting' : 'Tambah Aksi Konvergensi, Intervensi, atau Lokus Pekon' }}</span>
                        </h3>
                        <button v-if="editingActionId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEditAction">
                            <X class="w-3.5 h-3.5 inline" /> Batal
                        </button>
                    </div>

                    <form @submit.prevent="submitAction" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kategori *</label>
                            <select v-model="actionForm.category" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option v-for="c in categoryOptions" :key="c.value" :value="c.value">{{ c.label }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">No. Urut / Aksi</label>
                            <input v-model.number="actionForm.step_number" type="number" min="1" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-6">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Judul Aksi / Program / Lokus Pekon *</label>
                            <input v-model="actionForm.title" type="text" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Kecamatan (Khusus Lokus)</label>
                            <select v-model="actionForm.district_name" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]">
                                <option value="">— Seluruh Kabupaten —</option>
                                <option v-for="d in districts" :key="d.id" :value="d.name">{{ d.name }}</option>
                            </select>
                        </div>
                        <div class="md:col-span-3">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Label Target / Status</label>
                            <input v-model="actionForm.target_label" type="text" placeholder="100% Terlaksana / Cakupan >= 90%" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Progres (%)</label>
                            <input v-model.number="actionForm.progress_percent" type="number" step="0.1" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                        </div>
                        <div class="md:col-span-4">
                            <label class="block text-xs font-bold text-slate-700 mb-1">OPD Pengampu</label>
                            <input v-model="actionForm.lead_opd" type="text" placeholder="BAPPERIDA, Dinas Kesehatan..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12">
                            <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi Program / Intervensi *</label>
                            <textarea v-model="actionForm.description" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                            <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                                <input v-model="actionForm.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                <span>Tampilkan di halaman publik /stunting</span>
                            </label>
                            <button type="submit" :disabled="actionForm.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                                <Loader2 v-if="actionForm.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ editingActionId ? 'Simpan Perubahan' : 'Tambah Data' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                        <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                            Daftar Aksi, Intervensi &amp; Lokus ({{ filteredActions.length }})
                        </h3>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button type="button" :class="[categoryFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="categoryFilter = 'all'">
                                Semua ({{ actions.length }})
                            </button>
                            <button v-for="c in categoryOptions" :key="c.value" type="button" :class="[categoryFilter === c.value ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="categoryFilter = c.value">
                                {{ c.label }}
                            </button>
                        </div>
                    </div>

                    <ul class="divide-y divide-slate-100">
                        <li v-for="a in filteredActions" :key="a.id" class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70">
                            <div class="space-y-1 min-w-0">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold uppercase">
                                        {{ categoryLabel(a.category) }} #{{ a.step_number }}
                                    </span>
                                    <span v-if="a.district_name" class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                        Kec. {{ a.district_name }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[10px] font-extrabold tabular-nums">
                                        {{ a.progress_percent }}%
                                    </span>
                                    <span :class="[a.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                        <CheckCircle2 v-if="a.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ a.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ a.title }}</h4>
                                <p class="text-[11px] text-slate-500 line-clamp-1">{{ a.lead_opd }} — {{ a.description }}</p>
                            </div>
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                                <button type="button" :disabled="togglingActionId === a.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="toggleAction(a)">
                                    {{ a.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEditAction(a)">
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>
                                <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteAction(a)">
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
