<script setup lang="ts">
import { computed, ref } from 'vue';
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
    Calendar,
    MapPin,
    ExternalLink,
    Search,
} from 'lucide-vue-next';

interface AdminAgendaItem {
    id: string;
    title: string;
    slug: string;
    category: string;
    organizer: string;
    location: string;
    maps_url: string | null;
    summary: string;
    description: string;
    start_at: string;
    end_at: string;
    status: 'ongoing' | 'upcoming' | 'completed' | string;
    is_published: boolean;
}

interface Props {
    agendas: AdminAgendaItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'Agenda Kegiatan' },
];

const bidangOptions = ['UMUM', 'PPE', 'PPM', 'PSDA', 'IPW', 'RIDA'];

const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const statusFilter = ref<'all' | 'ongoing' | 'upcoming' | 'completed'>('all');
const searchQuery = ref('');

const toLocalDatetimeInput = (iso: string): string => {
    try {
        const d = new Date(iso);
        const parts = new Intl.DateTimeFormat('en-CA', {
            timeZone: 'Asia/Jakarta',
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            hour12: false,
        }).formatToParts(d);
        const get = (t: string) => parts.find((p) => p.type === t)?.value ?? '00';
        return `${get('year')}-${get('month')}-${get('day')}T${get('hour')}:${get('minute')}`;
    } catch {
        return '';
    }
};

const defaultStartInput = () => toLocalDatetimeInput(new Date(Date.now() + 24 * 3600 * 1000).toISOString());
const defaultEndInput = () => toLocalDatetimeInput(new Date(Date.now() + 27 * 3600 * 1000).toISOString());

const form = useForm({
    title: '',
    category: 'PPE',
    organizer: 'Bidang Perencanaan, Pengendalian & Evaluasi (PPE)',
    location: 'Aula Utama BAPPERIDA Kabupaten Pringsewu',
    maps_url: 'https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7',
    summary: '',
    description: '',
    start_at: defaultStartInput(),
    end_at: defaultEndInput(),
    is_published: true,
});

const filteredAgendas = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    return props.agendas.filter((a) => {
        const matchStatus = statusFilter.value === 'all' || a.status === statusFilter.value;
        const matchQuery =
            !q ||
            a.title.toLowerCase().includes(q) ||
            a.location.toLowerCase().includes(q) ||
            a.category.toLowerCase().includes(q);
        return matchStatus && matchQuery;
    });
});

const formatDateTime = (iso: string): string => {
    try {
        return (
            new Intl.DateTimeFormat('id-ID', {
                timeZone: 'Asia/Jakarta',
                day: '2-digit',
                month: 'short',
                year: 'numeric',
                hour: '2-digit',
                minute: '2-digit',
                hour12: false,
            }).format(new Date(iso)) + ' WIB'
        );
    } catch {
        return iso;
    }
};

const startEdit = (item: AdminAgendaItem) => {
    editingId.value = item.id;
    form.title = item.title;
    form.category = item.category;
    form.organizer = item.organizer;
    form.location = item.location;
    form.maps_url = item.maps_url ?? '';
    form.summary = item.summary;
    form.description = item.description;
    form.start_at = toLocalDatetimeInput(item.start_at);
    form.end_at = toLocalDatetimeInput(item.end_at);
    form.is_published = item.is_published;
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.category = 'PPE';
    form.organizer = 'Bidang Perencanaan, Pengendalian & Evaluasi (PPE)';
    form.location = 'Aula Utama BAPPERIDA Kabupaten Pringsewu';
    form.maps_url = 'https://maps.app.goo.gl/dRhFrkzwfKyPEmFA7';
    form.start_at = defaultStartInput();
    form.end_at = defaultEndInput();
    form.is_published = true;
    form.clearErrors();
};

const submit = () => {
    if (form.processing) return;

    const options = {
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Agenda Diperbarui' : 'Agenda Ditambahkan',
                'Jadwal kegiatan berhasil disimpan ke MariaDB.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            const msg = Object.values(errors)[0] || 'Periksa kembali input agenda Anda.';
            notify.error('Gagal Menyimpan', msg);
        },
    };

    if (editingId.value) {
        form.put(`/admin/agenda/${editingId.value}`, options);
    } else {
        form.post('/admin/agenda', options);
    }
};

const handleToggle = (item: AdminAgendaItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;
    router.patch(
        `/admin/agenda/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.info(
                    item.is_published ? 'Agenda Disembunyikan' : 'Agenda Dipublikasikan',
                    `"${item.title.slice(0, 60)}" berhasil diperbarui.`
                );
            },
            onError: () => notify.error('Gagal', 'Tidak dapat memperbarui status agenda.'),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (item: AdminAgendaItem) => {
    const ok = await confirmAction({
        title: 'Hapus Agenda?',
        text: `Agenda "${item.title}" akan dihapus dari portal publik.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;

    router.delete(`/admin/agenda/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Agenda Dihapus', 'Agenda berhasil dihapus dari daftar aktif.');
            if (editingId.value === item.id) cancelEdit();
        },
        onError: () => notify.error('Gagal Menghapus', 'Terjadi kendala saat menghapus agenda.'),
    });
};
</script>

<template>
    <Head title="Agenda Kegiatan - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Agenda Kegiatan" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Agenda & Jadwal Kegiatan
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Status Sedang Berjalan, Akan Datang, dan Terlaksana dihitung otomatis berdasarkan waktu WIB.
                    </p>
                </div>
                <a
                    href="/agenda"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Calendar class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Lihat Timeline Publik</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Form Tambah / Ubah Agenda -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? 'Ubah Agenda Kegiatan' : 'Tambah Agenda Baru' }}</span>
                    </h3>
                    <button
                        v-if="editingId"
                        type="button"
                        class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                        @click="cancelEdit"
                    >
                        <X class="w-3.5 h-3.5" />
                        <span>Batal Ubah</span>
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 lg:grid-cols-12 gap-5">
                    <div class="lg:col-span-8 space-y-4">
                        <div>
                            <label for="ag_title" class="block text-xs font-bold text-slate-700 mb-1">
                                Nama / Judul Agenda <span class="text-rose-600">*</span>
                            </label>
                            <input
                                id="ag_title"
                                v-model="form.title"
                                type="text"
                                required
                                maxlength="255"
                                placeholder="Contoh: Forum Verifikasi Rancangan Awal RKPD 2027..."
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-sm font-semibold text-slate-900 focus:border-[#006c3a] outline-none"
                            />
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div>
                                <label for="ag_organizer" class="block text-xs font-bold text-slate-700 mb-1">
                                    Penyelenggara / Unit Kerja <span class="text-rose-600">*</span>
                                </label>
                                <input
                                    id="ag_organizer"
                                    v-model="form.organizer"
                                    type="text"
                                    required
                                    maxlength="200"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                                />
                            </div>
                            <div>
                                <label for="ag_location" class="block text-xs font-bold text-slate-700 mb-1">
                                    Lokasi / Ruang Kegiatan <span class="text-rose-600">*</span>
                                </label>
                                <input
                                    id="ag_location"
                                    v-model="form.location"
                                    type="text"
                                    required
                                    maxlength="255"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                                />
                            </div>
                        </div>

                        <div>
                            <label for="ag_summary" class="block text-xs font-bold text-slate-700 mb-1">
                                Ringkasan Singkat <span class="text-rose-600">*</span>
                            </label>
                            <textarea
                                id="ag_summary"
                                v-model="form.summary"
                                rows="2"
                                required
                                maxlength="600"
                                placeholder="Ringkasan singkat yang tampil pada kartu beranda dan timeline..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                            />
                        </div>

                        <div>
                            <label for="ag_description" class="block text-xs font-bold text-slate-700 mb-1">
                                Uraian Lengkap Agenda <span class="text-rose-600">*</span>
                            </label>
                            <textarea
                                id="ag_description"
                                v-model="form.description"
                                rows="5"
                                required
                                placeholder="Tuliskan detail agenda, peserta, susunan acara, dan informasi penting lainnya..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs sm:text-sm text-slate-800 leading-relaxed focus:border-[#006c3a] outline-none"
                            />
                        </div>
                    </div>

                    <div class="lg:col-span-4 space-y-4">
                        <div>
                            <label for="ag_category" class="block text-xs font-bold text-slate-700 mb-1">
                                Bidang Penyelenggara <span class="text-rose-600">*</span>
                            </label>
                            <select
                                id="ag_category"
                                v-model="form.category"
                                class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-bold text-slate-800 focus:border-[#006c3a] outline-none"
                            >
                                <option v-for="b in bidangOptions" :key="b" :value="b">
                                    Bidang {{ b }}
                                </option>
                            </select>
                        </div>

                        <div>
                            <label for="ag_start" class="block text-xs font-bold text-slate-700 mb-1">
                                Tanggal & Jam Mulai (WIB) <span class="text-rose-600">*</span>
                            </label>
                            <input
                                id="ag_start"
                                v-model="form.start_at"
                                type="datetime-local"
                                required
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                            />
                            <p v-if="form.errors.start_at" class="text-xs text-rose-600 mt-1">{{ form.errors.start_at }}</p>
                        </div>

                        <div>
                            <label for="ag_end" class="block text-xs font-bold text-slate-700 mb-1">
                                Tanggal & Jam Selesai (WIB) <span class="text-rose-600">*</span>
                            </label>
                            <input
                                id="ag_end"
                                v-model="form.end_at"
                                type="datetime-local"
                                required
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                            />
                            <p v-if="form.errors.end_at" class="text-xs text-rose-600 mt-1">{{ form.errors.end_at }}</p>
                        </div>

                        <div>
                            <label for="ag_maps" class="block text-xs font-bold text-slate-700 mb-1">
                                Tautan Google Maps (Opsional)
                            </label>
                            <input
                                id="ag_maps"
                                v-model="form.maps_url"
                                type="url"
                                placeholder="https://maps.app.goo.gl/..."
                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                            />
                        </div>

                        <label class="flex items-center gap-2.5 p-2.5 rounded-md border border-slate-200 bg-slate-50 cursor-pointer">
                            <input v-model="form.is_published" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span class="text-xs font-semibold text-slate-700">Publikasikan di portal publik</span>
                        </label>

                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss w-full inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] disabled:opacity-65 transition-all cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                            <Save v-else class="w-4 h-4" />
                            <span>{{ form.processing ? 'Menyimpan...' : editingId ? 'Simpan Perubahan' : 'Simpan Agenda' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Agenda -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-4 border-b border-slate-100 flex flex-col md:flex-row md:items-center justify-between gap-3">
                    <div class="flex flex-wrap items-center gap-1.5">
                        <button
                            v-for="tab in [
                                { id: 'all', label: 'Semua' },
                                { id: 'ongoing', label: 'Sedang Berjalan' },
                                { id: 'upcoming', label: 'Akan Datang' },
                                { id: 'completed', label: 'Selesai' },
                            ]"
                            :key="tab.id"
                            type="button"
                            :class="[
                                statusFilter === tab.id
                                    ? 'bg-[#024425] text-white'
                                    : 'bg-slate-100 text-slate-600 hover:bg-slate-200',
                                'px-3 py-1.5 rounded-sm text-xs font-bold transition-colors cursor-pointer',
                            ]"
                            @click="statusFilter = tab.id as any"
                        >
                            {{ tab.label }}
                        </button>
                    </div>

                    <div class="relative w-full md:w-64">
                        <Search class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            v-model="searchQuery"
                            type="text"
                            placeholder="Cari agenda..."
                            class="w-full pl-9 pr-3 py-1.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                </div>

                <div v-if="filteredAgendas.length === 0" class="p-10 text-center text-xs text-slate-500">
                    Tidak ada agenda yang sesuai filter.
                </div>

                <ul v-else class="divide-y divide-slate-100">
                    <li
                        v-for="item in filteredAgendas"
                        :key="item.id"
                        :class="[
                            editingId === item.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50/70',
                            'p-4 sm:px-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4 transition-colors',
                        ]"
                    >
                        <div class="min-w-0 flex-1 space-y-1">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-bold">
                                    {{ item.category }}
                                </span>
                                <span
                                    v-if="item.status === 'ongoing'"
                                    class="px-2 py-0.5 rounded-xs bg-emerald-100 text-[#024425] text-[10px] font-extrabold"
                                >
                                    Sedang Berjalan
                                </span>
                                <span
                                    v-else-if="item.status === 'upcoming'"
                                    class="px-2 py-0.5 rounded-xs bg-sky-50 text-sky-800 border border-sky-200 text-[10px] font-bold"
                                >
                                    Akan Datang
                                </span>
                                <span
                                    v-else
                                    class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-500 text-[10px] font-semibold"
                                >
                                    Terlaksana
                                </span>
                                <span
                                    :class="[
                                        item.is_published
                                            ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                            : 'bg-slate-100 text-slate-500 border-slate-200',
                                        'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border',
                                    ]"
                                >
                                    <CheckCircle2 v-if="item.is_published" class="w-2.5 h-2.5 text-[#006c3a]" />
                                    <PauseCircle v-else class="w-2.5 h-2.5" />
                                    <span>{{ item.is_published ? 'Terbit' : 'Draft' }}</span>
                                </span>
                            </div>

                            <h4 class="text-xs sm:text-sm font-bold text-slate-900">
                                {{ item.title }}
                            </h4>

                            <div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px] text-slate-500">
                                <span class="inline-flex items-center gap-1">
                                    <Calendar class="w-3 h-3 text-[#006c3a]" />
                                    {{ formatDateTime(item.start_at) }}
                                </span>
                                <span class="inline-flex items-center gap-1">
                                    <MapPin class="w-3 h-3 text-slate-400" />
                                    {{ item.location }}
                                </span>
                            </div>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <a
                                v-if="item.is_published"
                                :href="`/agenda/${item.slug}`"
                                target="_blank"
                                rel="noopener noreferrer"
                                title="Lihat Detail Publik"
                                class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425]"
                            >
                                <ExternalLink class="w-3.5 h-3.5" />
                            </a>
                            <button
                                type="button"
                                :disabled="togglingId === item.id"
                                class="px-2.5 py-1.5 rounded-sm text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 text-slate-700 cursor-pointer disabled:opacity-50"
                                @click="handleToggle(item)"
                            >
                                <Loader2 v-if="togglingId === item.id" class="w-3 h-3 animate-spin" />
                                <span v-else>{{ item.is_published ? 'Draft' : 'Terbitkan' }}</span>
                            </button>
                            <button
                                type="button"
                                title="Ubah"
                                class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer"
                                @click="startEdit(item)"
                            >
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button
                                type="button"
                                title="Hapus"
                                class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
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
