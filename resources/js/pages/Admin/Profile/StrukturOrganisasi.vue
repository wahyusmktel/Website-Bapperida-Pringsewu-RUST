<script setup lang="ts">
import { ref } from 'vue';
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import EmployeeSearchSelect from '@/components/EmployeeSearchSelect.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Network,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    ExternalLink,
    X,
    Eye,
    EyeOff,
} from 'lucide-vue-next';

interface OrgNodeItem {
    id: string;
    employee_id: string | null;
    unit_code: string;
    level_type: string;
    position_title: string;
    full_unit_name: string;
    official_name: string;
    nip: string;
    is_functional: boolean;
    has_functional_group: boolean;
    sort_order: number;
    is_active: boolean;
}

interface EmployeeOption {
    id: string;
    name: string;
    nip: string | null;
    rank_grade: string;
    position: string;
    category: string;
}

interface Props {
    nodes: OrgNodeItem[];
    employees: EmployeeOption[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Struktur Organisasi' },
];

const levelLabels: Record<string, string> = {
    kaban: 'Level 1 — Kepala Badan',
    sekretaris: 'Level 2 — Sekretaris Badan',
    sekretariat_unit: 'Level 2B — Subbag / JF Sekretariat',
    bidang: 'Level 3 — Kepala Bidang Teknis',
};

const editingId = ref<string | null>(null);
const showForm = ref(false);

const form = useForm({
    employee_id: '',
    unit_code: '',
    level_type: 'bidang',
    position_title: '',
    full_unit_name: '',
    official_name: '',
    nip: '',
    is_functional: false,
    has_functional_group: true,
    sort_order: 10,
    is_active: true,
});

const onSelectEmployee = () => {
    const emp = props.employees.find((e) => e.id === form.employee_id);
    if (!emp) return;
    form.official_name = emp.name;
    if (!form.position_title || !editingId.value) {
        form.position_title = emp.position;
    }
    form.nip = emp.nip || '';
};

const openCreate = () => {
    editingId.value = null;
    form.reset();
    form.employee_id = '';
    form.level_type = 'bidang';
    form.has_functional_group = true;
    form.is_active = true;
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const openEdit = (item: OrgNodeItem) => {
    editingId.value = item.id;
    const matched = item.employee_id
        ? props.employees.find((e) => e.id === item.employee_id)
        : props.employees.find(
              (e) => e.name.trim().toLowerCase() === item.official_name.trim().toLowerCase()
          );
    form.employee_id = matched?.id || item.employee_id || '';
    form.unit_code = item.unit_code;
    form.level_type = item.level_type;
    form.position_title = item.position_title;
    form.full_unit_name = item.full_unit_name;
    form.official_name = matched?.name || item.official_name;
    form.nip = matched?.nip || item.nip || '';
    form.is_functional = item.is_functional;
    form.has_functional_group = item.has_functional_group;
    form.sort_order = item.sort_order;
    form.is_active = item.is_active;
    showForm.value = true;
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const submit = () => {
    if (form.processing) return;
    if (editingId.value) {
        form.put(`/admin/profil/struktur-organisasi/${editingId.value}`, {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Data Diperbarui', 'Posisi pada Struktur Organisasi berhasil diperbarui.');
                showForm.value = false;
                editingId.value = null;
            },
            onError: (errors: Record<string, string>) => {
                notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa isian formulir.');
            },
        });
    } else {
        form.post('/admin/profil/struktur-organisasi', {
            preserveScroll: true,
            onSuccess: () => {
                notify.success('Jabatan Ditambahkan', 'Posisi baru berhasil ditambahkan ke bagan SOTK.');
                showForm.value = false;
                form.reset();
            },
            onError: (errors: Record<string, string>) => {
                notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa isian formulir.');
            },
        });
    }
};

const toggleItem = (item: OrgNodeItem) => {
    router.patch(
        `/admin/profil/struktur-organisasi/${item.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.success('Status Diperbarui', `Tampilan "${item.position_title}" diubah.`),
        }
    );
};

const deleteItem = async (item: OrgNodeItem) => {
    const ok = await confirmAction({
        title: `Hapus ${item.position_title}?`,
        text: `Pejabat "${item.official_name}" akan dihapus dari bagan Struktur Organisasi.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/profil/struktur-organisasi/${item.id}`, {
        preserveScroll: true,
        onSuccess: () => notify.success('Dihapus', `Posisi "${item.position_title}" berhasil dihapus.`),
    });
};
</script>

<template>
    <Head title="Struktur Organisasi - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Struktur Organisasi" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Pengelolaan Profil &amp; Kelembagaan (Perbup No. 38 Tahun 2025)
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Manajemen Bagan Struktur Organisasi (SOTK)
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        href="/profil/struktur-organisasi"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <Network class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Bagan Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                    <button
                        type="button"
                        class="nav-gloss inline-flex items-center gap-1.5 px-4 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer"
                        @click="openCreate"
                    >
                        <Plus class="w-3.5 h-3.5" />
                        <span>Tambah Posisi / Jabatan</span>
                    </button>
                </div>
            </div>

            <!-- Form Tambah / Ubah -->
            <section v-if="showForm" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 sm:p-6 space-y-4">
                <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                    <h3 class="text-sm font-extrabold text-[#024425]">
                        {{ editingId ? 'Ubah Data Pejabat / Posisi SOTK' : 'Tambah Posisi Baru di Struktur Organisasi' }}
                    </h3>
                    <button type="button" class="text-slate-500 hover:text-slate-800 cursor-pointer" @click="showForm = false">
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="md:col-span-2 bg-emerald-50/70 border border-emerald-200/80 rounded-md p-3.5">
                        <div class="flex flex-wrap items-center justify-between gap-2 mb-1">
                            <label class="block text-xs font-extrabold text-[#024425]">
                                Pilih Pegawai dari Data Pokok (Statistik Pegawai) *
                            </label>
                            <Link
                                href="/admin/profil/statistik-pegawai"
                                class="text-[11px] font-bold text-[#006c3a] hover:underline"
                            >
                                Ubah Identitas / NIP di Statistik Pegawai →
                            </Link>
                        </div>
                        <EmployeeSearchSelect
                            v-model="form.employee_id"
                            :employees="employees"
                            :required="!editingId"
                            subtitle-mode="position"
                            placeholder="-- Pilih Pegawai dari Data Pokok --"
                            @select="onSelectEmployee"
                        />
                        <p class="mt-1.5 text-[11px] text-slate-600">
                            Identitas pejabat (Nama, NIP, Pangkat) terintegrasi langsung dengan <strong class="text-[#024425]">Data Pokok Pegawai</strong>. Cukup lengkapi atribut struktur organisasi di bawah ini.
                        </p>
                    </div>

                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap Pejabat (Data Pokok)</label>
                        <input
                            v-model="form.official_name"
                            type="text"
                            readonly
                            placeholder="Otomatis terisi setelah memilih pegawai..."
                            class="w-full px-3 py-2.5 rounded-md border border-slate-200 bg-slate-100 text-slate-600 text-xs font-bold outline-none cursor-not-allowed"
                        />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">NIP Pejabat (Data Pokok)</label>
                        <input
                            v-model="form.nip"
                            type="text"
                            readonly
                            placeholder="Otomatis tampil dari data Statistik Pegawai"
                            class="w-full px-3 py-2.5 rounded-md border border-slate-200 bg-slate-100 text-slate-600 text-xs font-mono outline-none cursor-not-allowed"
                        />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Kode Unit *</label>
                        <input v-model="form.unit_code" type="text" required placeholder="Contoh: KABAN / PPE / IPW / UMPEG" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono font-bold uppercase outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tingkat / Posisi pada Bagan *</label>
                        <select v-model="form.level_type" class="w-full px-3 py-2.5 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="kaban">Level 1 — Kepala Badan (Puncak)</option>
                            <option value="sekretaris">Level 2 — Sekretaris Badan (Cabang Kanan)</option>
                            <option value="sekretariat_unit">Level 2B — Subbag / JF Sekretariat</option>
                            <option value="bidang">Level 3 — Kepala Bidang Teknis</option>
                        </select>
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Label Jabatan pada Bagan *</label>
                        <input v-model="form.position_title" type="text" required placeholder="Contoh: KABID PPE / KASUBBAG UMPEG" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap Unit Kerja / Bidang</label>
                        <input v-model="form.full_unit_name" type="text" placeholder="Bidang Perencanaan, Pengendalian dan Evaluasi" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Urutan Tampil</label>
                        <input v-model.number="form.sort_order" type="number" min="0" max="999" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="flex flex-wrap items-center gap-5 pt-4">
                        <label class="inline-flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input v-model="form.is_functional" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Jabatan Fungsional (Garis Putus-putus)</span>
                        </label>
                        <label class="inline-flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input v-model="form.has_functional_group" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Tampilkan Kotak JF di Bawahnya</span>
                        </label>
                    </div>

                    <div class="md:col-span-2 flex justify-end gap-2 pt-2 border-t border-slate-100">
                        <button type="button" class="px-4 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-700 cursor-pointer" @click="showForm = false">
                            Batal
                        </button>
                        <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan' : 'Tambahkan ke Bagan' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Node Struktur Organisasi -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Posisi &amp; Pejabat dalam Bagan SOTK ({{ nodes.length }})
                    </h3>
                </div>
                <ul class="divide-y divide-slate-100">
                    <li
                        v-for="item in nodes"
                        :key="item.id"
                        class="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3 hover:bg-slate-50/70"
                    >
                        <div class="space-y-1 min-w-0">
                            <div class="flex flex-wrap items-center gap-1.5">
                                <span class="px-2 py-0.5 rounded-xs bg-[#024425] text-white text-[10px] font-mono font-bold">
                                    {{ item.unit_code }}
                                </span>
                                <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">
                                    {{ levelLabels[item.level_type] || item.level_type }}
                                </span>
                                <span
                                    :class="[
                                        item.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200',
                                        'px-2 py-0.5 rounded-xs border text-[10px] font-bold',
                                    ]"
                                >
                                    {{ item.is_active ? 'Tampil' : 'Disembunyikan' }}
                                </span>
                            </div>
                            <h4 class="text-xs sm:text-sm font-extrabold text-slate-900">
                                {{ item.position_title }} — {{ item.official_name }}
                            </h4>
                            <p class="text-[11px] text-slate-500">
                                NIP. <span class="font-mono font-semibold text-slate-700">{{ item.nip }}</span>
                                <span v-if="item.full_unit_name"> • {{ item.full_unit_name }}</span>
                            </p>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end sm:self-center">
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-slate-100 text-slate-600 cursor-pointer"
                                :title="item.is_active ? 'Sembunyikan' : 'Tampilkan'"
                                @click="toggleItem(item)"
                            >
                                <EyeOff v-if="item.is_active" class="w-3.5 h-3.5" />
                                <Eye v-else class="w-3.5 h-3.5" />
                            </button>
                            <button
                                type="button"
                                class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-emerald-200 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white text-[11px] font-bold cursor-pointer transition-colors"
                                @click="openEdit(item)"
                            >
                                <Pencil class="w-3 h-3" />
                                <span>Ubah</span>
                            </button>
                            <button
                                type="button"
                                class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer"
                                title="Hapus"
                                @click="deleteItem(item)"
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
