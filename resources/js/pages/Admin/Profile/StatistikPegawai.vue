<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    BarChart3,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    ExternalLink,
    X,
    Eye,
    EyeOff,
    Search,
} from 'lucide-vue-next';

interface EmployeeItem {
    id: string;
    sort_order: number;
    name: string;
    nip: string | null;
    rank_grade: string;
    position: string;
    category: string;
    is_active: boolean;
}

interface Props {
    employees: EmployeeItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Statistik Pegawai' },
];

const searchQuery = ref('');
const categoryFilter = ref('Semua');
const editingId = ref<string | null>(null);
const showForm = ref(false);

const form = useForm({
    sort_order: props.employees.length + 1,
    name: '',
    nip: '',
    rank_grade: '',
    position: '',
    category: 'Fungsional',
    is_active: true,
});

const filteredEmployees = computed(() => {
    const q = searchQuery.value.toLowerCase().trim();
    return props.employees.filter((e) => {
        const mCat = categoryFilter.value === 'Semua' || e.category === categoryFilter.value;
        const mQ =
            !q ||
            e.name.toLowerCase().includes(q) ||
            (e.nip || '').toLowerCase().includes(q) ||
            e.rank_grade.toLowerCase().includes(q) ||
            e.position.toLowerCase().includes(q);
        return mCat && mQ;
    });
});

const openCreate = () => {
    editingId.value = null;
    form.reset();
    form.sort_order = props.employees.length + 1;
    form.nip = '';
    form.category = 'Fungsional';
    form.is_active = true;
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const openEdit = (item: EmployeeItem) => {
    editingId.value = item.id;
    form.sort_order = item.sort_order;
    form.name = item.name;
    form.nip = item.nip || '';
    form.rank_grade = item.rank_grade;
    form.position = item.position;
    form.category = item.category;
    form.is_active = item.is_active;
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const submit = () => {
    if (form.processing) return;
    if (editingId.value) {
        form.put(`/admin/profil/statistik-pegawai/${editingId.value}`, {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Data Diperbarui', 'Data pegawai berhasil diperbarui.');
                showForm.value = false;
                editingId.value = null;
            },
            onError: (errors: Record<string, string>) => {
                notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa isian formulir.');
            },
        });
    } else {
        form.post('/admin/profil/statistik-pegawai', {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Pegawai Ditambahkan', 'Data pegawai baru masuk ke daftar nominatif.');
                showForm.value = false;
                form.reset();
            },
            onError: (errors: Record<string, string>) => {
                notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa isian formulir.');
            },
        });
    }
};

const toggleItem = (item: EmployeeItem) => {
    router.patch(
        `/admin/profil/statistik-pegawai/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.success('Status Diperbarui', `Status tampil "${item.name}" diubah.`),
        }
    );
};

const deleteItem = async (item: EmployeeItem) => {
    const ok = await confirmAction({
        title: `Hapus Data ${item.name}?`,
        text: 'Pegawai ini akan dihapus dari daftar nominatif dan statistik publik.',
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/profil/statistik-pegawai/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Dihapus', `Data pegawai "${item.name}" berhasil dihapus.`),
    });
};
</script>

<template>
    <Head title="Statistik Pegawai - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Statistik Pegawai" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Data Pokok Pegawai — Sumber Tunggal Profil Pejabat &amp; Struktur Organisasi
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Manajemen Data &amp; Statistik Pegawai ({{ employees.length }})
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/profil/statistik-pegawai"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <BarChart3 class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Halaman Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                    <button
                        type="button"
                        class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        @click="openCreate"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Pegawai</span>
                    </button>
                </div>
            </div>

            <!-- Form Tambah / Ubah -->
            <section v-if="showForm" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                    <h3 class="text-sm font-extrabold text-[#024425]">
                        {{ editingId ? 'Ubah Data Pegawai' : 'Tambah Pegawai Baru' }}
                    </h3>
                    <button type="button" class="text-slate-500 hover:text-slate-800 cursor-pointer" @click="showForm = false">
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap &amp; Gelar *</label>
                        <input v-model="form.name" type="text" required placeholder="Contoh: Budi Santoso, S.Kom" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">NIP Pejabat / Pegawai</label>
                        <input v-model="form.nip" type="text" maxlength="40" placeholder="Contoh: 19850724 201001 2 016" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Pangkat / Golongan *</label>
                        <input v-model="form.rank_grade" type="text" required placeholder="Contoh: Penata/ III.c atau IX" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Jabatan *</label>
                        <input v-model="form.position" type="text" required placeholder="Contoh: Perencana Ahli Muda" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">Rumpun Jabatan *</label>
                            <select v-model="form.category" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                                <option value="Struktural">Struktural</option>
                                <option value="Fungsional">Fungsional</option>
                                <option value="Pelaksana/PPPK">Pelaksana/PPPK</option>
                            </select>
                        </div>
                        <div>
                            <label class="block text-xs font-bold text-slate-700 mb-1">No. Urut</label>
                            <input v-model.number="form.sort_order" type="number" min="1" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                        </div>
                    </div>

                    <div class="md:col-span-2 flex justify-end gap-2 pt-2 border-t border-slate-100">
                        <button type="button" class="px-4 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-700 cursor-pointer" @click="showForm = false">
                            Batal
                        </button>
                        <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan' : 'Tambahkan Pegawai' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Pegawai -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Nominatif ({{ filteredEmployees.length }})
                    </h3>
                    <div class="flex flex-wrap items-center gap-2">
                        <div class="relative">
                            <Search class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                            <input v-model="searchQuery" type="text" placeholder="Cari pegawai..." class="pl-8 pr-3 py-1.5 rounded-xs border border-slate-200 text-xs outline-none focus:border-[#006c3a]" />
                        </div>
                        <select v-model="categoryFilter" class="px-2.5 py-1.5 rounded-xs border border-slate-200 bg-white text-xs font-semibold">
                            <option value="Semua">Semua Rumpun</option>
                            <option value="Struktural">Struktural</option>
                            <option value="Fungsional">Fungsional</option>
                            <option value="Pelaksana/PPPK">Pelaksana/PPPK</option>
                        </select>
                    </div>
                </div>

                <div class="overflow-x-auto">
                    <table class="w-full text-left border-collapse text-xs">
                        <thead>
                            <tr class="bg-slate-50 border-b border-slate-200 text-[10px] font-extrabold uppercase tracking-wider text-slate-500">
                                <th class="py-2.5 px-4 w-12 text-center">No</th>
                                <th class="py-2.5 px-4">Nama Pegawai</th>
                                <th class="py-2.5 px-4">Pangkat / Golongan</th>
                                <th class="py-2.5 px-4">Jabatan</th>
                                <th class="py-2.5 px-4">Rumpun</th>
                                <th class="py-2.5 px-4 text-right">Aksi</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-slate-100">
                            <tr v-for="item in filteredEmployees" :key="item.id" class="hover:bg-slate-50/70">
                                <td class="py-2.5 px-4 text-center font-mono font-bold text-slate-500">{{ item.sort_order }}</td>
                                <td class="py-2.5 px-4 font-bold text-slate-900">
                                    <div>
                                        {{ item.name }}
                                        <span v-if="!item.is_active" class="ml-1.5 px-1.5 py-0.5 rounded-xs bg-slate-100 text-slate-500 text-[9px] font-bold">Nonaktif</span>
                                    </div>
                                    <div v-if="item.nip" class="text-[10px] font-mono font-medium text-slate-500 mt-0.5">
                                        NIP. {{ item.nip }}
                                    </div>
                                </td>
                                <td class="py-2.5 px-4 font-mono text-[11px] text-[#024425] font-semibold">{{ item.rank_grade }}</td>
                                <td class="py-2.5 px-4 text-slate-700">{{ item.position }}</td>
                                <td class="py-2.5 px-4">
                                    <span class="px-2 py-0.5 rounded-xs bg-emerald-50 text-[#024425] text-[10px] font-bold">{{ item.category }}</span>
                                </td>
                                <td class="py-2.5 px-4 text-right">
                                    <div class="inline-flex items-center gap-1">
                                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-slate-100 text-slate-600 cursor-pointer" @click="toggleItem(item)">
                                            <EyeOff v-if="item.is_active" class="w-3.5 h-3.5" />
                                            <Eye v-else class="w-3.5 h-3.5" />
                                        </button>
                                        <button type="button" class="p-1.5 rounded-xs border border-emerald-200 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white cursor-pointer" @click="openEdit(item)">
                                            <Pencil class="w-3.5 h-3.5" />
                                        </button>
                                        <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="deleteItem(item)">
                                            <Trash2 class="w-3.5 h-3.5" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>
