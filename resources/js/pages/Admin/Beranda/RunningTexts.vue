<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Megaphone,
    Plus,
    Save,
    Pencil,
    Trash2,
    Loader2,
    Eye,
    Link as LinkIcon,
    X,
    CheckCircle2,
    PauseCircle,
} from 'lucide-vue-next';

interface RunningTextItem {
    id: string;
    content: string;
    link_url: string | null;
    sort_order: number;
    is_active: boolean;
    created_at: string;
    updated_at: string;
}

interface Props {
    items: RunningTextItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Teks Berjalan' },
];

const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);

const form = useForm({
    content: '',
    link_url: '',
    sort_order: (props.items?.length ?? 0) + 1,
    is_active: true,
});

const activeItems = computed(() =>
    props.items.filter((item) => item.is_active)
);

const startEdit = (item: RunningTextItem) => {
    editingId.value = item.id;
    form.content = item.content;
    form.link_url = item.link_url ?? '';
    form.sort_order = item.sort_order;
    form.is_active = item.is_active;
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.sort_order = (props.items?.length ?? 0) + 1;
    form.is_active = true;
    form.clearErrors();
};

const submit = () => {
    if (form.processing) return;

    if (editingId.value) {
        form.put(`/admin/beranda/teks-berjalan/${editingId.value}`, {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Berhasil Diperbarui', 'Teks berjalan telah diperbarui di halaman publik.');
                cancelEdit();
            },
            onError: (errors) => {
                const msg = Object.values(errors)[0] || 'Periksa kembali input Anda.';
                notify.error('Gagal Memperbarui', msg);
            },
        });
    } else {
        form.post('/admin/beranda/teks-berjalan', {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Berhasil Ditambahkan', 'Teks berjalan baru telah disimpan dan tampil di portal.');
                cancelEdit();
            },
            onError: (errors) => {
                const msg = Object.values(errors)[0] || 'Periksa kembali input Anda.';
                notify.error('Gagal Menyimpan', msg);
            },
        });
    }
};

const handleToggle = (item: RunningTextItem) => {
    if (togglingId.value) return;
    togglingId.value = item.id;

    router.patch(
        `/admin/beranda/teks-berjalan/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => {
                notify.info(
                    item.is_active ? 'Teks Dinonaktifkan' : 'Teks Diaktifkan',
                    item.is_active
                        ? 'Informasi disembunyikan dari pita berjalan publik.'
                        : 'Informasi kini tampil pada pita berjalan publik.'
                );
            },
            onError: () => {
                notify.error('Gagal Mengubah Status', 'Terjadi kendala saat memperbarui status.');
            },
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (item: RunningTextItem) => {
    const confirmed = await confirmAction({
        title: 'Hapus Teks Berjalan?',
        text: `Informasi "${item.content.slice(0, 90)}${item.content.length > 90 ? '…' : ''}" akan dihapus dari daftar aktif.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });

    if (!confirmed) return;

    router.delete(`/admin/beranda/teks-berjalan/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Berhasil Dihapus', 'Teks berjalan telah dihapus dari daftar aktif.');
            if (editingId.value === item.id) {
                cancelEdit();
            }
        },
        onError: () => {
            notify.error('Gagal Menghapus', 'Terjadi kendala saat menghapus data.');
        },
    });
};
</script>

<template>
    <Head title="Teks Berjalan - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Teks Berjalan" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Page Title -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Teks Berjalan (Running Text)
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Tambah, urutkan, aktifkan, atau perbarui pengumuman berjalan yang tampil di bawah header navigasi.
                    </p>
                </div>
                <div class="text-xs font-semibold text-slate-500">
                    Aktif: <span class="font-extrabold text-[#024425]">{{ activeItems.length }}</span> dari {{ items.length }} informasi
                </div>
            </div>

            <!-- LIVE MARQUEE PREVIEW -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3 border-b border-slate-100 flex items-center justify-between">
                    <span class="inline-flex items-center gap-2 text-xs font-bold text-[#024425]">
                        <Eye class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Pratinjau Langsung Pita Berjalan</span>
                    </span>
                    <span class="text-[11px] text-slate-400">
                        Arahkan kursor untuk menjeda
                    </span>
                </div>

                <div class="bg-[#024425] px-4 py-2.5">
                    <div
                        v-if="activeItems.length > 0"
                        class="flex items-center gap-3 rounded-md bg-[#065F46] border border-emerald-700/60 p-1.5 pr-3 overflow-hidden"
                    >
                        <div class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-[#024425] text-white text-[11px] font-bold tracking-wide uppercase shrink-0">
                            <Megaphone class="w-3.5 h-3.5 text-amber-300 shrink-0" />
                            <span>Info Terkini</span>
                        </div>

                        <div class="marquee-wrapper relative flex-1 overflow-hidden">
                            <div class="pointer-events-none absolute inset-y-0 left-0 w-6 bg-gradient-to-r from-[#065F46] to-transparent z-10" />
                            <div class="pointer-events-none absolute inset-y-0 right-0 w-6 bg-gradient-to-l from-[#065F46] to-transparent z-10" />

                            <div class="animate-bapperida-marquee items-center">
                                <div class="flex items-center shrink-0">
                                    <span
                                        v-for="item in activeItems"
                                        :key="`prev-a-${item.id}`"
                                        class="inline-flex items-center text-xs font-medium text-white/95 whitespace-nowrap"
                                    >
                                        <span>{{ item.content }}</span>
                                        <span class="mx-6 w-1.5 h-1.5 rounded-full bg-amber-300 shrink-0" aria-hidden="true" />
                                    </span>
                                </div>
                                <div class="flex items-center shrink-0" aria-hidden="true">
                                    <span
                                        v-for="item in activeItems"
                                        :key="`prev-b-${item.id}`"
                                        class="inline-flex items-center text-xs font-medium text-white/95 whitespace-nowrap"
                                    >
                                        <span>{{ item.content }}</span>
                                        <span class="mx-6 w-1.5 h-1.5 rounded-full bg-amber-300 shrink-0" />
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>
                    <div v-else class="text-center text-xs text-emerald-100/75 py-2">
                        Belum ada teks berjalan yang aktif. Pita informasi akan otomatis tersembunyi di halaman publik.
                    </div>
                </div>
            </section>

            <!-- GRID: FORM + LIST -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                <!-- Left: Add / Edit Form -->
                <div class="lg:col-span-5 bg-white rounded-md border border-slate-200/90 shadow-2xs p-5">
                    <div class="flex items-center justify-between pb-3 mb-4 border-b border-slate-100">
                        <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                            <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                            <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                            <span>{{ editingId ? 'Ubah Teks Berjalan' : 'Tambah Teks Berjalan' }}</span>
                        </h3>
                        <button
                            v-if="editingId"
                            type="button"
                            class="inline-flex items-center gap-1 text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer"
                            @click="cancelEdit"
                        >
                            <X class="w-3.5 h-3.5" />
                            <span>Batal</span>
                        </button>
                    </div>

                    <form @submit.prevent="submit" class="space-y-4">
                        <!-- Content -->
                        <div class="space-y-1.5">
                            <div class="flex items-center justify-between">
                                <label for="content" class="text-xs font-bold text-slate-700">
                                    Isi Pengumuman / Teks Berjalan <span class="text-rose-600">*</span>
                                </label>
                                <span class="text-[10px] text-slate-400 tabular-nums">
                                    {{ form.content.length }}/500
                                </span>
                            </div>
                            <textarea
                                id="content"
                                v-model="form.content"
                                rows="4"
                                maxlength="500"
                                required
                                placeholder="Contoh: Musrenbang RKPD Kabupaten Pringsewu Tahun 2027 dibuka untuk partisipasi publik..."
                                class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs text-slate-900 leading-relaxed focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none resize-y"
                            />
                            <p v-if="form.errors.content" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.content }}
                            </p>
                        </div>

                        <!-- Optional Link -->
                        <div class="space-y-1.5">
                            <label for="link_url" class="block text-xs font-bold text-slate-700">
                                Tautan Tujuan (Opsional)
                            </label>
                            <div class="relative">
                                <LinkIcon class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                                <input
                                    id="link_url"
                                    v-model="form.link_url"
                                    type="text"
                                    placeholder="/dokumen/perencanaan atau https://..."
                                    class="w-full pl-9 pr-3 py-2 rounded-md border border-slate-300 text-xs text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                            </div>
                            <p class="text-[11px] text-slate-400">
                                Jika diisi, pengunjung dapat mengklik teks berjalan untuk membuka halaman terkait.
                            </p>
                            <p v-if="form.errors.link_url" class="text-xs text-rose-600 font-medium">
                                {{ form.errors.link_url }}
                            </p>
                        </div>

                        <!-- Sort Order & Active -->
                        <div class="grid grid-cols-2 gap-3">
                            <div class="space-y-1.5">
                                <label for="sort_order" class="block text-xs font-bold text-slate-700">
                                    Urutan Tampil
                                </label>
                                <input
                                    id="sort_order"
                                    v-model.number="form.sort_order"
                                    type="number"
                                    min="0"
                                    max="9999"
                                    class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-900 focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15 outline-none"
                                />
                            </div>

                            <div class="space-y-1.5">
                                <span class="block text-xs font-bold text-slate-700">Status</span>
                                <label class="flex items-center gap-2 px-3 py-2 rounded-md border border-slate-300 bg-slate-50 cursor-pointer h-[34px]">
                                    <input
                                        v-model="form.is_active"
                                        type="checkbox"
                                        class="w-4 h-4 accent-[#024425] cursor-pointer"
                                    />
                                    <span class="text-xs font-semibold text-slate-700">
                                        {{ form.is_active ? 'Aktif' : 'Draft' }}
                                    </span>
                                </label>
                            </div>
                        </div>

                        <!-- Submit -->
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="nav-gloss w-full inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] disabled:opacity-65 disabled:cursor-not-allowed transition-all shadow-xs cursor-pointer"
                        >
                            <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                            <Save v-else class="w-4 h-4" />
                            <span>
                                {{
                                    form.processing
                                        ? 'Menyimpan...'
                                        : editingId
                                          ? 'Simpan Perubahan'
                                          : 'Tambahkan ke Daftar'
                                }}
                            </span>
                        </button>
                    </form>
                </div>

                <!-- Right: Existing Running Texts List -->
                <div class="lg:col-span-7 bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                    <div class="px-5 py-4 border-b border-slate-100 flex items-center justify-between">
                        <div>
                            <h3 class="text-sm font-bold text-[#024425]">
                                Daftar Teks Berjalan
                            </h3>
                            <p class="text-xs text-slate-500 mt-0.5">
                                Diurutkan berdasarkan nomor urutan terkecil ke terbesar
                            </p>
                        </div>
                    </div>

                    <div v-if="items.length === 0" class="p-10 text-center text-xs text-slate-500">
                        Belum ada data teks berjalan. Silakan tambahkan melalui formulir di samping.
                    </div>

                    <ul v-else class="divide-y divide-slate-100">
                        <li
                            v-for="item in items"
                            :key="item.id"
                            :class="[
                                editingId === item.id ? 'bg-emerald-50/50' : 'hover:bg-slate-50/70',
                                'p-4 sm:px-5 transition-colors flex flex-col sm:flex-row sm:items-start justify-between gap-3',
                            ]"
                        >
                            <div class="flex items-start gap-3 min-w-0 flex-1">
                                <span class="w-7 h-7 rounded-sm bg-slate-100 border border-slate-200 text-xs font-extrabold text-[#024425] flex items-center justify-center shrink-0 tabular-nums mt-0.5">
                                    {{ item.sort_order }}
                                </span>

                                <div class="min-w-0 space-y-1.5">
                                    <p class="text-xs sm:text-sm font-medium text-slate-800 leading-relaxed">
                                        {{ item.content }}
                                    </p>
                                    <div class="flex flex-wrap items-center gap-2 text-[11px]">
                                        <span
                                            :class="[
                                                item.is_active
                                                    ? 'bg-emerald-50 text-[#024425] border-emerald-200'
                                                    : 'bg-slate-100 text-slate-500 border-slate-200',
                                                'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs font-bold border',
                                            ]"
                                        >
                                            <CheckCircle2 v-if="item.is_active" class="w-3 h-3 text-[#006c3a]" />
                                            <PauseCircle v-else class="w-3 h-3" />
                                            <span>{{ item.is_active ? 'Aktif' : 'Nonaktif' }}</span>
                                        </span>

                                        <span
                                            v-if="item.link_url"
                                            class="inline-flex items-center gap-1 text-slate-500 font-mono text-[10px] bg-slate-50 border border-slate-200 px-2 py-0.5 rounded-xs max-w-[240px] truncate"
                                        >
                                            <LinkIcon class="w-3 h-3 text-[#006c3a] shrink-0" />
                                            <span class="truncate">{{ item.link_url }}</span>
                                        </span>
                                    </div>
                                </div>
                            </div>

                            <!-- Action Buttons -->
                            <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-start">
                                <button
                                    type="button"
                                    :disabled="togglingId === item.id"
                                    :title="item.is_active ? 'Nonaktifkan' : 'Aktifkan'"
                                    class="px-2.5 py-1.5 rounded-sm text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 text-slate-700 transition-colors cursor-pointer disabled:opacity-50"
                                    @click="handleToggle(item)"
                                >
                                    <Loader2 v-if="togglingId === item.id" class="w-3.5 h-3.5 animate-spin" />
                                    <span v-else>{{ item.is_active ? 'Nonaktifkan' : 'Aktifkan' }}</span>
                                </button>

                                <button
                                    type="button"
                                    title="Ubah"
                                    class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-emerald-50 hover:border-[#006c3a]/40 text-slate-600 hover:text-[#024425] transition-colors cursor-pointer"
                                    @click="startEdit(item)"
                                >
                                    <Pencil class="w-3.5 h-3.5" />
                                </button>

                                <button
                                    type="button"
                                    title="Hapus"
                                    class="p-1.5 rounded-sm border border-slate-200 bg-white hover:bg-rose-50 hover:border-rose-300 text-slate-600 hover:text-rose-700 transition-colors cursor-pointer"
                                    @click="handleDelete(item)"
                                >
                                    <Trash2 class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </li>
                    </ul>
                </div>
            </div>
        </div>
    </AdminLayout>
</template>
