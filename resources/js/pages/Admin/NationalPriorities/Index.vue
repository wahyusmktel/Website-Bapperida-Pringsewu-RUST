<script setup lang="ts">
import { ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    Flag,
    ExternalLink,
} from 'lucide-vue-next';

interface NationalPriorityItem {
    id: string;
    code: string;
    title: string;
    description: string;
    realization_percent: number;
    target_percent: number;
    status_indicator: string;
    icon_key: string;
    period_label: string;
    regional_alignment: string | null;
    sort_order: number;
    is_active: boolean;
}

interface Props {
    items: NationalPriorityItem[];
}

defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Prioritas Nasional' },
];

const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);

const form = useForm({
    code: 'PN-10',
    title: '',
    description: '',
    realization_percent: 85,
    target_percent: 95,
    status_indicator: 'positive',
    icon_key: 'chart',
    period_label: 'RPJMN 2025–2029',
    regional_alignment: '',
    sort_order: 10,
    is_active: true,
});

const startEdit = (item: NationalPriorityItem) => {
    editingId.value = item.id;
    form.code = item.code;
    form.title = item.title;
    form.description = item.description;
    form.realization_percent = item.realization_percent;
    form.target_percent = item.target_percent;
    form.status_indicator = item.status_indicator;
    form.icon_key = item.icon_key;
    form.period_label = item.period_label;
    form.regional_alignment = item.regional_alignment ?? '';
    form.sort_order = item.sort_order;
    form.is_active = item.is_active;
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.code = 'PN-10';
    form.realization_percent = 85;
    form.target_percent = 95;
    form.status_indicator = 'positive';
    form.icon_key = 'chart';
    form.period_label = 'RPJMN 2025–2029';
    form.sort_order = 10;
    form.is_active = true;
    form.clearErrors();
};

const submit = () => {
    if (form.processing) return;
    const opts = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Prioritas Nasional Diperbarui' : 'Prioritas Nasional Ditambahkan',
                'Data prioritas nasional berhasil disimpan ke MariaDB.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali input Anda.');
        },
    };
    if (editingId.value) {
        form.put(`/admin/prioritas-nasional/${editingId.value}`, opts);
    } else {
        form.post('/admin/prioritas-nasional', opts);
    }
};

const handleToggle = (item: NationalPriorityItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;
    router.patch(
        `/admin/prioritas-nasional/${item.id}/toggle`,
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

const handleDelete = async (item: NationalPriorityItem) => {
    const ok = await confirmAction({
        title: 'Hapus Prioritas Nasional?',
        text: `"${item.title}" akan dihapus dari halaman Prioritas Nasional.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/prioritas-nasional/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Data Dihapus', 'Item prioritas nasional berhasil dihapus.');
            if (editingId.value === item.id) cancelEdit();
        },
    });
};
</script>

<template>
    <Head title="Prioritas Nasional - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Prioritas Nasional" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Prioritas Pembangunan Nasional (PPN)
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Perbarui persentase realisasi, target, status indikator, dan penyelarasan program nasional di Pringsewu.
                    </p>
                </div>
                <a
                    href="/prioritas-nasional"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Flag class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Halaman Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Form -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Prioritas Nasional' : 'Tambah Prioritas Nasional' }}</span>
                    </h3>
                    <button
                        v-if="editingId"
                        type="button"
                        class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                        @click="cancelEdit"
                    >
                        <X class="w-3.5 h-3.5" /> Batal
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Kode *</label>
                        <input v-model="form.code" type="text" required placeholder="PN-01" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold uppercase outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-6">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Prioritas Nasional *</label>
                        <input v-model="form.title" type="text" required placeholder="Contoh: Meneguhkan Ketahanan Ekonomi" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-4">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Periode Dokumen</label>
                        <input v-model="form.period_label" type="text" placeholder="RPJMN 2025–2029" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Realisasi (%)</label>
                        <input v-model.number="form.realization_percent" type="number" min="0" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Target (%)</label>
                        <input v-model.number="form.target_percent" type="number" min="1" max="100" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-3">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Status Indikator</label>
                        <select v-model="form.status_indicator" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="positive">Positif (Hijau)</option>
                            <option value="stagnant">Stagnan (Amber)</option>
                            <option value="negative">Perlu Percepatan (Merah)</option>
                        </select>
                    </div>
                    <div class="md:col-span-3">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Ikon</label>
                        <select v-model="form.icon_key" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="chart">Ekonomi</option>
                            <option value="map">Wilayah</option>
                            <option value="users">SDM</option>
                            <option value="heart">Kebudayaan</option>
                            <option value="road">Infrastruktur</option>
                            <option value="leaf">Lingkungan</option>
                            <option value="shield">Layanan Publik</option>
                            <option value="scale">Reformasi Birokrasi</option>
                            <option value="landmark">Tata Kelola</option>
                        </select>
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Urutan</label>
                        <input v-model.number="form.sort_order" type="number" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-12">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi &amp; Kontribusi Daerah *</label>
                        <textarea v-model="form.description" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-8">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Penyelarasan Bidang / Program Daerah</label>
                        <input v-model="form.regional_alignment" type="text" placeholder="Contoh: Selaras dengan Bidang PSDA & Program UMKM" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-4 flex items-end justify-between gap-3">
                        <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer pb-2">
                            <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Tampilkan</span>
                        </label>
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan' : 'Simpan Data' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- List -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <ul class="divide-y divide-slate-100">
                    <li
                        v-for="item in items"
                        :key="item.id"
                        :class="[
                            editingId === item.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50/70',
                            'px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3',
                        ]"
                    >
                        <div class="min-w-0 space-y-1">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">{{ item.code }}</span>
                                <span class="px-2 py-0.5 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[10px] font-extrabold tabular-nums">
                                    {{ item.realization_percent }}% / Target {{ item.target_percent }}%
                                </span>
                                <span
                                    :class="[
                                        item.is_active
                                            ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                            : 'bg-slate-100 text-slate-500 border-slate-200',
                                        'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                    ]"
                                >
                                    <CheckCircle2 v-if="item.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                    <PauseCircle v-else class="w-2.5 h-2.5" />
                                    <span>{{ item.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                </span>
                            </div>
                            <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ item.title }}</h4>
                            <p class="text-[11px] text-slate-500 line-clamp-1">{{ item.description }}</p>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button
                                type="button"
                                :disabled="togglingId === item.id"
                                class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer"
                                @click="handleToggle(item)"
                            >
                                {{ item.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                            </button>
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                @click="startEdit(item)"
                            >
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                @click="handleDelete(item)"
                            >
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>
