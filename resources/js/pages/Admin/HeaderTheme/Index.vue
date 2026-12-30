<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import HeaderThemeOrnaments from '@/components/HeaderThemeOrnaments.vue';
import { HEADER_THEME_LIST, getHeaderThemeStyle } from '@/lib/headerThemes';
import { notify } from '@/lib/toast';
import {
    Palette,
    CalendarClock,
    CheckCircle2,
    RotateCcw,
    Save,
    Loader2,
    Plus,
    Trash2,
    Eye,
    Clock,
} from 'lucide-vue-next';

interface HeaderSchedule {
    id: string;
    theme_key: string;
    label: string;
    greeting: string;
    start_at: string;
    end_at: string;
    enabled: boolean;
}

interface HeaderThemeConfig {
    active_mode: 'default' | 'manual' | 'scheduled' | string;
    manual_theme: string;
    custom_greeting: string;
    show_ornaments: boolean;
    schedules: HeaderSchedule[];
}

interface ResolvedHeaderTheme {
    theme_key: string;
    label: string;
    greeting: string;
    show_ornaments: boolean;
    source: string;
    active_until?: string | null;
}

const props = defineProps<{
    config: HeaderThemeConfig;
    resolved: ResolvedHeaderTheme;
    nowWib: string;
}>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Dashboard', href: '/admin/dashboard' },
    { label: 'Pengelolaan Beranda' },
    { label: 'Header & Tema Hari Besar' },
];

const schedules = ref<HeaderSchedule[]>(
    (props.config.schedules || []).map((s) => ({ ...s }))
);

const previewKey = ref<string>(
    props.config.active_mode === 'manual'
        ? props.config.manual_theme
        : props.resolved.theme_key || 'default'
);

const form = useForm({
    active_mode: props.config.active_mode || 'default',
    manual_theme: props.config.manual_theme || 'default',
    custom_greeting: props.config.custom_greeting || '',
    show_ornaments: props.config.show_ornaments ?? true,
    schedules_json: '',
});

const previewTheme = computed(() => getHeaderThemeStyle(previewKey.value));
const previewGreeting = computed(() => {
    if (previewKey.value === 'default') return '';
    if (form.active_mode === 'manual' && form.custom_greeting.trim()) {
        return form.custom_greeting.trim();
    }
    const sch = schedules.value.find((s) => s.theme_key === previewKey.value);
    return sch?.greeting || previewTheme.value.defaultGreeting;
});

const selectThemeCard = (key: string) => {
    previewKey.value = key;
    if (key === 'default') {
        form.active_mode = 'default';
        form.manual_theme = 'default';
    } else {
        form.manual_theme = key;
        if (form.active_mode === 'default') {
            form.active_mode = 'manual';
        }
    }
};

const addSchedule = () => {
    schedules.value.push({
        id: `evt-${Date.now()}`,
        theme_key: 'idul_fitri',
        label: 'Event Hari Besar Baru',
        greeting: getHeaderThemeStyle('idul_fitri').defaultGreeting,
        start_at: props.nowWib || '2026-12-30T00:00',
        end_at: '2027-01-05T23:59',
        enabled: true,
    });
};

const removeSchedule = (idx: number) => {
    schedules.value.splice(idx, 1);
};

const onScheduleThemeChange = (sch: HeaderSchedule) => {
    const st = getHeaderThemeStyle(sch.theme_key);
    if (!sch.greeting.trim()) {
        sch.greeting = st.defaultGreeting;
    }
    previewKey.value = sch.theme_key;
};

const resetToDefault = () => {
    form.active_mode = 'default';
    form.manual_theme = 'default';
    previewKey.value = 'default';
    submit();
};

const submit = () => {
    if (form.processing) return;
    form.schedules_json = JSON.stringify(schedules.value);
    form.post('/admin/beranda/header', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Tema Header Disimpan', 'Pengaturan desain & jadwal event header berhasil diperbarui.');
        },
        onError: (errs: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errs)[0] || 'Periksa kembali konfigurasi header.');
        },
    });
};
</script>

<template>
    <Head title="Header & Tema Hari Besar - Admin BAPPERIDA Pringsewu" />

    <AdminLayout title="Header & Tema Hari Besar" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Page Header -->
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wider text-[#006c3a]">
                        Pengelolaan Beranda • Seasonal Header Theme
                    </span>
                    <h1 class="text-xl font-extrabold text-slate-900">Desain Header &amp; Penjadwalan Hari Besar</h1>
                    <p class="text-xs text-slate-500 mt-0.5">
                        Atur tampilan header khusus untuk perayaan hari besar (Idul Fitri, Ramadhan, HUT RI, HUT Pringsewu, Natal, Tahun Baru, Imlek) secara manual atau otomatis sesuai durasi tanggal WIB.
                    </p>
                </div>

                <button
                    type="button"
                    class="inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-lg border border-slate-300 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700 cursor-pointer shrink-0"
                    @click="resetToDefault"
                >
                    <RotateCcw class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Kembalikan ke Default Standar</span>
                </button>
            </div>

            <!-- Status Aktif Saat Ini -->
            <div class="bg-emerald-50/70 rounded-xl border border-emerald-200 px-5 py-3.5 flex flex-wrap items-center justify-between gap-3 text-xs">
                <div class="flex items-center gap-2.5">
                    <CheckCircle2 class="w-4 h-4 text-[#006c3a] shrink-0" />
                    <div>
                        <span class="font-bold text-[#024425]">Tema Aktif di Portal Publik Saat Ini:</span>
                        <strong class="ml-1.5 text-slate-900">{{ resolved.label }}</strong>
                        <span class="ml-2 px-2 py-0.5 rounded bg-white border border-emerald-200 text-[10px] font-bold uppercase text-[#024425]">
                            Mode: {{ resolved.source }}
                        </span>
                    </div>
                </div>
                <span class="inline-flex items-center gap-1 text-[11px] font-mono text-emerald-900/80">
                    <Clock class="w-3.5 h-3.5" /> Waktu Server WIB: {{ nowWib.replace('T', ' ') }}
                </span>
            </div>

            <!-- LIVE PREVIEW HEADER -->
            <section class="bg-white rounded-xl border border-slate-200 shadow-xs overflow-hidden">
                <div class="px-5 py-3 bg-slate-50 border-b border-slate-200 flex items-center justify-between gap-2">
                    <span class="text-xs font-extrabold text-[#024425] flex items-center gap-1.5">
                        <Eye class="w-4 h-4 text-[#006c3a]" />
                        <span>Live Preview Header: {{ previewTheme.name }}</span>
                    </span>
                    <span class="text-[11px] text-slate-500">Klik kartu tema di bawah untuk mencoba preview</span>
                </div>

                <!-- Simulasi Topbar + Header + Pita Ucapan -->
                <div class="border-b border-slate-200">
                    <!-- Topbar -->
                    <div
                        class="px-5 py-2 text-[11px] text-white/90 flex items-center justify-between transition-colors"
                        :style="{ backgroundColor: previewTheme.topbarBg }"
                    >
                        <span>30 Desember 2026 | 11.05 WIB</span>
                        <span class="font-bold tracking-wide">ID | EN</span>
                    </div>

                    <!-- Main Navbar Preview -->
                    <div
                        :class="[
                            previewTheme.headerBg,
                            previewTheme.headerBorder,
                            'relative px-5 py-3.5 border-b flex items-center justify-between overflow-hidden transition-all',
                        ]"
                    >
                        <HeaderThemeOrnaments :theme-key="previewTheme.key" :show-ornaments="form.show_ornaments" />

                        <div class="relative z-10 flex items-center gap-3">
                            <img src="/images/logo_pringsewu.png" alt="Logo" class="w-8 h-10 object-contain" />
                            <div>
                                <div class="text-sm font-black text-slate-900 leading-tight">BAPPERIDA</div>
                                <div class="text-[10px] font-bold text-[#006c3a] uppercase">Kabupaten Pringsewu</div>
                            </div>
                        </div>

                        <div class="relative z-10 hidden md:flex items-center gap-3 text-xs font-semibold text-slate-700">
                            <span class="px-2.5 py-1 rounded bg-emerald-50 text-[#024425] font-bold">Beranda</span>
                            <span>Profil</span>
                            <span>Dokumen</span>
                            <span>Berita</span>
                            <span>Penghargaan</span>
                            <span>Laporan</span>
                            <span class="px-3 py-1.5 rounded bg-[#024425] text-white font-bold">Layanan</span>
                        </div>
                    </div>

                    <!-- Pita Ucapan Hari Besar (hanya muncul pada tema event) -->
                    <div
                        v-if="previewTheme.key !== 'default' && previewGreeting"
                        :class="[
                            previewTheme.accentRibbonBg,
                            previewTheme.accentRibbonText,
                            'px-5 py-2 text-center text-xs font-bold tracking-wide flex items-center justify-center gap-2',
                        ]"
                    >
                        <span class="w-2 h-2 rounded-full shrink-0" :style="{ backgroundColor: previewTheme.accentDot }" />
                        <span>{{ previewGreeting }}</span>
                        <span class="w-2 h-2 rounded-full shrink-0" :style="{ backgroundColor: previewTheme.accentDot }" />
                    </div>
                </div>
            </section>

            <!-- FORM PENGATURAN MODE & PILIHAN DESAIN -->
            <form @submit.prevent="submit" class="space-y-6">
                <!-- Mode Aktivasi -->
                <section class="bg-white rounded-xl border border-slate-200 p-5 shadow-xs space-y-4">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <h2 class="text-sm font-extrabold text-[#024425] flex items-center gap-2">
                            <Palette class="w-4 h-4 text-[#006c3a]" />
                            <span>1. Mode Aktivasi Desain Header</span>
                        </h2>

                        <label class="inline-flex items-center gap-2 text-xs font-bold text-slate-700 cursor-pointer">
                            <input v-model="form.show_ornaments" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Tampilkan Ornamen Dekoratif Halus di Header</span>
                        </label>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-3 gap-3 text-xs">
                        <label
                            :class="[
                                form.active_mode === 'default'
                                    ? 'border-[#024425] bg-emerald-50/80 ring-1 ring-[#024425]'
                                    : 'border-slate-200 hover:bg-slate-50',
                                'p-4 rounded-xl border cursor-pointer transition-all space-y-1',
                            ]"
                            @click="previewKey = 'default'"
                        >
                            <div class="flex items-center gap-2 font-extrabold text-[#024425]">
                                <input v-model="form.active_mode" type="radio" value="default" class="accent-[#024425]" />
                                <span>Default (Standar Normal)</span>
                            </div>
                            <p class="text-[11px] text-slate-500 pl-5">
                                Menggunakan tampilan standar resmi BAPPERIDA Pringsewu setiap hari.
                            </p>
                        </label>

                        <label
                            :class="[
                                form.active_mode === 'manual'
                                    ? 'border-[#024425] bg-emerald-50/80 ring-1 ring-[#024425]'
                                    : 'border-slate-200 hover:bg-slate-50',
                                'p-4 rounded-xl border cursor-pointer transition-all space-y-1',
                            ]"
                        >
                            <div class="flex items-center gap-2 font-extrabold text-[#024425]">
                                <input v-model="form.active_mode" type="radio" value="manual" class="accent-[#024425]" />
                                <span>Aktifkan Tema Manual Sekarang</span>
                            </div>
                            <p class="text-[11px] text-slate-500 pl-5">
                                Langsung menampilkan 1 tema pilihan di portal publik sampai diubah kembali.
                            </p>
                        </label>

                        <label
                            :class="[
                                form.active_mode === 'scheduled'
                                    ? 'border-[#024425] bg-emerald-50/80 ring-1 ring-[#024425]'
                                    : 'border-slate-200 hover:bg-slate-50',
                                'p-4 rounded-xl border cursor-pointer transition-all space-y-1',
                            ]"
                        >
                            <div class="flex items-center gap-2 font-extrabold text-[#024425]">
                                <input v-model="form.active_mode" type="radio" value="scheduled" class="accent-[#024425]" />
                                <span>Otomatis Sesuai Jadwal Tanggal</span>
                            </div>
                            <p class="text-[11px] text-slate-500 pl-5">
                                Berubah otomatis sesuai durasi tanggal &amp; jam WIB, lalu otomatis kembali ke Default saat selesai.
                            </p>
                        </label>
                    </div>
                </section>

                <!-- Galeri 8 Pilihan Desain Tema -->
                <section class="bg-white rounded-xl border border-slate-200 p-5 shadow-xs space-y-4">
                    <h2 class="text-sm font-extrabold text-[#024425]">
                        2. Pilihan Desain Tema Hari Besar (Klik untuk Preview / Pilih Manual)
                    </h2>

                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
                        <button
                            v-for="t in HEADER_THEME_LIST"
                            :key="t.key"
                            type="button"
                            :class="[
                                (form.active_mode === 'manual' && form.manual_theme === t.key) ||
                                (form.active_mode === 'default' && t.key === 'default')
                                    ? 'border-[#024425] ring-2 ring-[#024425]/25 bg-emerald-50/40'
                                    : previewKey === t.key
                                      ? 'border-amber-400 bg-amber-50/30'
                                      : 'border-slate-200 hover:border-slate-300 bg-white',
                                'text-left p-3.5 rounded-xl border transition-all cursor-pointer space-y-2',
                            ]"
                            @click="selectThemeCard(t.key)"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <div class="flex items-center gap-1">
                                    <span
                                        v-for="(c, i) in t.swatchColors"
                                        :key="i"
                                        class="w-4 h-4 rounded-full border border-slate-300 shadow-2xs"
                                        :style="{ backgroundColor: c }"
                                    />
                                </div>
                                <span
                                    v-if="(form.active_mode === 'manual' && form.manual_theme === t.key) || (form.active_mode === 'default' && t.key === 'default')"
                                    class="text-[9.5px] font-extrabold px-2 py-0.5 rounded bg-[#024425] text-white"
                                >
                                    DIPILIH
                                </span>
                            </div>
                            <div class="text-xs font-extrabold text-slate-900">{{ t.name }}</div>
                            <p class="text-[10.5px] text-slate-500 leading-snug">{{ t.subtitle }}</p>
                        </button>
                    </div>

                    <div v-if="form.active_mode === 'manual' && form.manual_theme !== 'default'" class="pt-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">
                            Teks Ucapan Khusus di Pita Header (Opsional — kosongkan untuk ucapan standar bawaan)
                        </label>
                        <input
                            v-model="form.custom_greeting"
                            type="text"
                            maxlength="180"
                            :placeholder="getHeaderThemeStyle(form.manual_theme).defaultGreeting"
                            class="w-full px-3 py-2.5 rounded-lg border border-slate-300 text-xs outline-none focus:border-[#006c3a]"
                        />
                    </div>
                </section>

                <!-- Jadwal Otomatis Durasi Tanggal & Jam WIB -->
                <section class="bg-white rounded-xl border border-slate-200 p-5 shadow-xs space-y-4">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="text-sm font-extrabold text-[#024425] flex items-center gap-2">
                                <CalendarClock class="w-4 h-4 text-[#006c3a]" />
                                <span>3. Kalender Jadwal Otomatis Event Header (Durasi Tanggal &amp; Jam WIB)</span>
                            </h2>
                            <p class="text-[11px] text-slate-500 mt-0.5">
                                Aktifkan mode <strong>Otomatis Sesuai Jadwal Tanggal</strong> di atas agar header berubah otomatis saat memasuki rentang tanggal, dan otomatis kembali normal saat selesai.
                            </p>
                        </div>
                        <button
                            type="button"
                            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-emerald-50 hover:bg-emerald-100 border border-emerald-200 text-[#024425] text-xs font-bold cursor-pointer"
                            @click="addSchedule"
                        >
                            <Plus class="w-3.5 h-3.5" />
                            <span>Tambah Jadwal Event</span>
                        </button>
                    </div>

                    <div class="space-y-3">
                        <div
                            v-for="(sch, idx) in schedules"
                            :key="sch.id"
                            class="p-4 rounded-xl border border-slate-200 bg-slate-50/60 grid grid-cols-1 md:grid-cols-12 gap-3 items-end text-xs"
                        >
                            <div class="md:col-span-3">
                                <label class="block text-[10.5px] font-bold text-slate-600 mb-1">Desain Tema</label>
                                <select
                                    v-model="sch.theme_key"
                                    class="w-full px-2.5 py-2 rounded-lg border border-slate-300 bg-white font-semibold"
                                    @change="onScheduleThemeChange(sch)"
                                >
                                    <option
                                        v-for="t in HEADER_THEME_LIST.filter((x) => x.key !== 'default')"
                                        :key="t.key"
                                        :value="t.key"
                                    >
                                        {{ t.name }}
                                    </option>
                                </select>
                            </div>

                            <div class="md:col-span-3">
                                <label class="block text-[10.5px] font-bold text-slate-600 mb-1">Mulai Tayang (WIB)</label>
                                <input v-model="sch.start_at" type="datetime-local" class="w-full px-2.5 py-2 rounded-lg border border-slate-300 bg-white font-mono text-[11px]" />
                            </div>

                            <div class="md:col-span-3">
                                <label class="block text-[10.5px] font-bold text-slate-600 mb-1">Selesai Tayang (WIB)</label>
                                <input v-model="sch.end_at" type="datetime-local" class="w-full px-2.5 py-2 rounded-lg border border-slate-300 bg-white font-mono text-[11px]" />
                            </div>

                            <div class="md:col-span-3 flex items-center justify-between gap-2 pb-1">
                                <label class="inline-flex items-center gap-1.5 font-bold text-slate-700 cursor-pointer">
                                    <input v-model="sch.enabled" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                                    <span>Aktifkan</span>
                                </label>
                                <div class="flex items-center gap-1">
                                    <button
                                        type="button"
                                        title="Preview tema ini"
                                        class="p-1.5 rounded border border-slate-200 bg-white hover:bg-emerald-50 text-[#024425] cursor-pointer"
                                        @click="previewKey = sch.theme_key"
                                    >
                                        <Eye class="w-3.5 h-3.5" />
                                    </button>
                                    <button
                                        type="button"
                                        title="Hapus jadwal"
                                        class="p-1.5 rounded border border-rose-200 bg-white hover:bg-rose-50 text-rose-600 cursor-pointer"
                                        @click="removeSchedule(idx)"
                                    >
                                        <Trash2 class="w-3.5 h-3.5" />
                                    </button>
                                </div>
                            </div>

                            <div class="md:col-span-12">
                                <label class="block text-[10.5px] font-bold text-slate-600 mb-1">Teks Ucapan di Pita Header</label>
                                <input
                                    v-model="sch.greeting"
                                    type="text"
                                    maxlength="180"
                                    placeholder="Ucapan selamat hari besar..."
                                    class="w-full px-3 py-2 rounded-lg border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]"
                                />
                            </div>
                        </div>
                    </div>
                </section>

                <!-- Tombol Simpan -->
                <div class="flex items-center justify-end gap-3">
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="nav-gloss inline-flex items-center gap-2 px-6 py-3 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-extrabold shadow-sm cursor-pointer disabled:opacity-60"
                    >
                        <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                        <Save v-else class="w-4 h-4" />
                        <span>{{ form.processing ? 'Menyimpan...' : 'Simpan Pengaturan Header & Jadwal Event' }}</span>
                    </button>
                </div>
            </form>
        </div>
    </AdminLayout>
</template>
