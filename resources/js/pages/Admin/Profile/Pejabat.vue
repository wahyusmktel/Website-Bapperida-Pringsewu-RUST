<script setup lang="ts">
import { ref } from 'vue';
import { Head, Link, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import EmployeeSearchSelect from '@/components/EmployeeSearchSelect.vue';
import { notify } from '@/lib/toast';
import {
    Users,
    Pencil,
    Save,
    Loader2,
    ExternalLink,
    Upload,
    X,
    User,
    Network,
} from 'lucide-vue-next';

interface OfficialItem {
    id: string;
    employee_id: string | null;
    unit_code: string;
    level_type: string;
    position_title: string;
    full_unit_name: string;
    official_name: string;
    nip: string;
    photo_path: string | null;
    rank_grade: string | null;
    role_category: string | null;
    scope_summary: string | null;
    education: string[];
    experience: string[];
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
    officials: OfficialItem[];
    employees: EmployeeOption[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Profil & Kelembagaan' },
    { label: 'Profil Pejabat' },
];

const editingItem = ref<OfficialItem | null>(null);
const photoPreview = ref<string | null>(null);
const photoInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
    employee_id: '',
    official_name: '',
    nip: '',
    position_title: '',
    full_unit_name: '',
    rank_grade: '',
    role_category: '',
    scope_summary: '',
    education_lines: '',
    experience_lines: '',
    photo_file: null as File | null,
});

const onSelectEmployee = () => {
    const emp = props.employees.find((e) => e.id === form.employee_id);
    if (!emp) return;
    form.official_name = emp.name;
    form.nip = emp.nip || '';
    form.rank_grade = emp.rank_grade || '';
};

const openEdit = (item: OfficialItem) => {
    editingItem.value = item;
    const matched = item.employee_id
        ? props.employees.find((e) => e.id === item.employee_id)
        : props.employees.find(
              (e) => e.name.trim().toLowerCase() === item.official_name.trim().toLowerCase()
          );
    form.employee_id = matched?.id || item.employee_id || '';
    form.official_name = matched?.name || item.official_name;
    form.nip = matched?.nip || item.nip || '';
    form.position_title = item.position_title;
    form.full_unit_name = item.full_unit_name;
    form.rank_grade = matched?.rank_grade || item.rank_grade || '';
    form.role_category = item.role_category ?? '';
    form.scope_summary = item.scope_summary ?? '';
    form.education_lines = (item.education ?? []).join('\n');
    form.experience_lines = (item.experience ?? []).join('\n');
    form.photo_file = null;
    photoPreview.value = item.photo_path;
    if (photoInputRef.value) photoInputRef.value.value = '';
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const onSelectPhoto = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.photo_file = file;
    photoPreview.value = URL.createObjectURL(file);
};

const submit = () => {
    if (!editingItem.value || form.processing) return;
    form.post(`/admin/profil/pejabat/${editingItem.value.id}`, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                'Profil Pejabat Diperbarui',
                'Data dan foto pejabat tersinkron otomatis ke halaman Profil Pejabat & Struktur Organisasi.'
            );
            editingItem.value = null;
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa isian formulir.');
        },
    });
};
</script>

<template>
    <Head title="Profil Pejabat - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Profil Pejabat" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Header Bar -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Tersinkron Otomatis dengan Bagan Struktur Organisasi (SOTK)
                    </span>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Manajemen Profil &amp; Foto Pejabat BAPPERIDA
                    </h2>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <Link
                        href="/admin/profil/struktur-organisasi"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700"
                    >
                        <Network class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Kelola Posisi SOTK</span>
                    </Link>
                    <a
                        href="/profil/pejabat"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425]"
                    >
                        <Users class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Lihat Halaman Publik</span>
                        <ExternalLink class="w-3.5 h-3.5" />
                    </a>
                </div>
            </div>

            <!-- Form Edit Profil & Foto Pejabat -->
            <section v-if="editingItem" class="bg-white rounded-md border border-emerald-300 shadow-sm p-5 sm:p-6 space-y-5">
                <div class="flex items-center justify-between pb-2 border-b border-slate-100">
                    <div>
                        <span class="text-[10px] font-mono font-extrabold text-[#006c3a]">{{ editingItem.unit_code }}</span>
                        <h3 class="text-sm font-extrabold text-[#024425]">
                            Ubah Profil Pejabat: {{ editingItem.official_name }}
                        </h3>
                    </div>
                    <button type="button" class="text-slate-500 hover:text-slate-800 cursor-pointer" @click="editingItem = null">
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <form @submit.prevent="submit" class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <!-- Integrasi Data Pokok Pegawai -->
                    <div class="md:col-span-2 bg-emerald-50/70 border border-emerald-200/80 rounded-md p-3.5">
                        <div class="flex flex-wrap items-center justify-between gap-2 mb-1">
                            <label class="block text-xs font-extrabold text-[#024425]">
                                Pegawai Pengampu Jabatan (Sumber: Data Pokok Statistik Pegawai)
                            </label>
                            <Link
                                href="/admin/profil/statistik-pegawai"
                                class="text-[11px] font-bold text-[#006c3a] hover:underline"
                            >
                                Edit Identitas / NIP / Pangkat di Statistik Pegawai →
                            </Link>
                        </div>
                        <EmployeeSearchSelect
                            v-model="form.employee_id"
                            :employees="employees"
                            subtitle-mode="rank"
                            placeholder="-- Pilih Pegawai dari Data Pokok --"
                            @select="onSelectEmployee"
                        />
                        <p class="mt-1.5 text-[11px] text-slate-600">
                            Nama, NIP, dan Pangkat/Golongan otomatis diambil dari <strong class="text-[#024425]">Statistik Pegawai</strong>. Halaman ini khusus melengkapi foto resmi, riwayat pendidikan, dan pengalaman jabatan.
                        </p>
                    </div>

                    <!-- Upload Foto Resmi -->
                    <div class="md:col-span-2 flex flex-col sm:flex-row sm:items-center gap-4 p-4 rounded-sm bg-slate-50 border border-slate-200">
                        <div class="w-20 h-24 rounded-sm border border-slate-300 bg-white overflow-hidden flex items-center justify-center shrink-0">
                            <img v-if="photoPreview" :src="photoPreview" alt="Preview" class="w-full h-full object-cover object-top" />
                            <User v-else class="w-8 h-8 text-slate-400" />
                        </div>
                        <div class="space-y-1.5">
                            <span class="block text-xs font-bold text-slate-800">Foto Resmi Pejabat (JPG/PNG/WebP — Maks 4 MB)</span>
                            <label
                                for="pejabat_photo_input"
                                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-xs font-bold cursor-pointer transition-colors"
                            >
                                <Upload class="w-3.5 h-3.5" />
                                <span>{{ photoPreview ? 'Ganti Foto Pejabat' : 'Unggah Foto Pejabat' }}</span>
                            </label>
                            <input id="pejabat_photo_input" ref="photoInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectPhoto" />
                        </div>
                    </div>

                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Lengkap &amp; Gelar (Data Pokok)</label>
                        <input v-model="form.official_name" type="text" readonly class="w-full px-3 py-2.5 rounded-md border border-slate-200 bg-slate-100 text-slate-600 text-xs font-bold outline-none cursor-not-allowed" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">NIP Resmi (Data Pokok)</label>
                        <input v-model="form.nip" type="text" readonly class="w-full px-3 py-2.5 rounded-md border border-slate-200 bg-slate-100 text-slate-600 text-xs font-mono outline-none cursor-not-allowed" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Pangkat / Golongan (Data Pokok)</label>
                        <input v-model="form.rank_grade" type="text" readonly placeholder="Otomatis dari Statistik Pegawai" class="w-full px-3 py-2.5 rounded-md border border-slate-200 bg-slate-100 text-slate-600 text-xs font-mono outline-none cursor-not-allowed" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Kategori Peran</label>
                        <input v-model="form.role_category" type="text" placeholder="Pimpinan Tinggi Pratama / Pejabat Administrator" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Label Jabatan SOTK *</label>
                        <input v-model="form.position_title" type="text" required class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Nama Unit Kerja / Jabatan Lengkap</label>
                        <input v-model="form.full_unit_name" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Fokus Substansi / Ringkasan Tugas</label>
                        <input v-model="form.scope_summary" type="text" class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Riwayat Pendidikan (1 item per baris)</label>
                        <textarea v-model="form.education_lines" rows="4" placeholder="Doktoral Studi Pembangunan Daerah, Universitas Lampung&#10;Magister Ilmu Pemerintahan, Universitas Lampung" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1">Pengalaman Jabatan (1 item per baris)</label>
                        <textarea v-model="form.experience_lines" rows="4" placeholder="Kepala BAPPERIDA Kabupaten Pringsewu..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-2 flex justify-end gap-2 pt-2 border-t border-slate-100">
                        <button type="button" class="px-4 py-2 rounded-md border border-slate-300 text-xs font-bold text-slate-700 cursor-pointer" @click="editingItem = null">
                            Batal
                        </button>
                        <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>Simpan Profil Pejabat</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Kartu Pejabat -->
            <section class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                <div
                    v-for="item in officials"
                    :key="item.id"
                    class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-4 flex items-start gap-3.5 justify-between"
                >
                    <div class="flex items-start gap-3 min-w-0">
                        <div class="w-14 h-18 rounded-xs overflow-hidden border border-slate-200 bg-slate-100 shrink-0 flex items-center justify-center">
                            <img v-if="item.photo_path" :src="item.photo_path" :alt="item.official_name" class="w-full h-full object-cover object-top" />
                            <User v-else class="w-6 h-6 text-slate-400" />
                        </div>
                        <div class="min-w-0 space-y-0.5">
                            <span class="inline-block px-1.5 py-0.5 rounded-xs bg-emerald-50 text-[#024425] border border-emerald-200 text-[9px] font-extrabold uppercase">
                                {{ item.unit_code }}
                            </span>
                            <h4 class="text-xs font-extrabold text-slate-900 truncate">{{ item.official_name }}</h4>
                            <p class="text-[11px] text-[#006c3a] font-semibold line-clamp-1">{{ item.position_title }}</p>
                            <p class="text-[10px] font-mono text-slate-500">NIP. {{ item.nip }}</p>
                        </div>
                    </div>

                    <button
                        type="button"
                        class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-xs border border-emerald-200 bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white text-[11px] font-bold cursor-pointer shrink-0 transition-colors"
                        @click="openEdit(item)"
                    >
                        <Pencil class="w-3 h-3" />
                        <span>Edit</span>
                    </button>
                </div>
            </section>
        </div>
    </AdminLayout>
</template>
