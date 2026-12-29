<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted } from 'vue';
import { useForm, usePage, Head, Link } from '@inertiajs/vue3';
import { notify } from '@/lib/toast';
import { alertError, alertInfo } from '@/lib/swal';
import {
    Lock,
    Mail,
    Eye,
    EyeOff,
    LogIn,
    ArrowLeft,
    RefreshCw,
    Loader2,
    KeyRound,
    MapPin,
    ChevronLeft,
    ChevronRight,
    HelpCircle,
} from 'lucide-vue-next';

interface CaptchaPayload {
    image: string;
    token: string;
    expires_in: number;
}

interface Props {
    captcha: CaptchaPayload;
}

const props = defineProps<Props>();
const page = usePage();

const officePhone = computed<string>(() => {
    const fc = (page.props as any)?.footerConfig;
    const ss = (page.props as any)?.siteSettings;
    return fc?.phone || ss?.office_phone || '0729 - 7081363';
});

const copyrightText = computed<string>(() => {
    const fc = (page.props as any)?.footerConfig;
    return fc?.copyright_text || '© 2026 BAPPERIDA Kabupaten Pringsewu. Hak Cipta Dilindungi Undang-Undang.';
});

const showPassword = ref(false);
const isRefreshingCaptcha = ref(false);
const isFormMounted = ref(false);
const captchaImage = ref(props.captcha.image);

const heroSlides = [
    {
        id: 1,
        image: '/images/hero/hero_welcome_arch.jpg',
        landmark: 'Tugu Selamat Datang Pringsewu',
        subtitle: 'Gerbang Ikonik Kabupaten Pringsewu, Provinsi Lampung',
    },
    {
        id: 2,
        image: '/images/hero/hero_way_sekampung.jpg',
        landmark: 'Bendungan Way Sekampung',
        subtitle: 'Infrastruktur Strategis Ketahanan Pangan & Pengairan Daerah',
    },
    {
        id: 3,
        image: '/images/hero/hero_tugu_gajah.jpg',
        landmark: 'Tugu Gajah Pringsewu',
        subtitle: 'Simbol Harmoni Pembangunan & Identitas Masyarakat Lampung',
    },
];

const currentSlideIndex = ref(0);
let slideTimer: ReturnType<typeof setInterval> | null = null;

const nextSlide = () => {
    currentSlideIndex.value = (currentSlideIndex.value + 1) % heroSlides.length;
};

const prevSlide = () => {
    currentSlideIndex.value = (currentSlideIndex.value - 1 + heroSlides.length) % heroSlides.length;
};

const form = useForm({
    email: '',
    password: '',
    captcha_code: '',
    captcha_token: props.captcha.token,
    remember: true,
    website_url: '', // Anti-bot honeypot
});

const getCsrfToken = (): string => {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const refreshCaptcha = async (showToast = true) => {
    if (isRefreshingCaptcha.value) return;
    isRefreshingCaptcha.value = true;

    try {
        const res = await fetch('/admin/captcha/refresh', {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                'X-XSRF-TOKEN': getCsrfToken(),
            },
            credentials: 'same-origin',
        });

        if (!res.ok) {
            throw new Error('Gagal memuat ulang CAPTCHA');
        }

        const data = (await res.json()) as CaptchaPayload;
        captchaImage.value = data.image;
        form.captcha_token = data.token;
        form.captcha_code = '';
        form.clearErrors('captcha_code');

        if (showToast) {
            notify.info('Kode CAPTCHA Diperbarui', 'Silakan ketik 6 karakter baru yang tampil.');
        }
    } catch {
        notify.error('Gagal Memuat CAPTCHA', 'Periksa koneksi Anda atau muat ulang halaman.');
    } finally {
        isRefreshingCaptcha.value = false;
    }
};

const handleCaptchaInput = (event: Event) => {
    const target = event.target as HTMLInputElement;
    form.captcha_code = target.value.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 6);
};

const openHelpDialog = () => {
    void alertInfo(
        'Bantuan Akses Administrator',
        `Demi keamanan sistem pemerintahan, pemulihan akun atau reset kata sandi hanya dilakukan melalui Super Administrator Bidang Sekretariat BAPPERIDA Kabupaten Pringsewu (Telp: ${officePhone.value}).`
    );
};

const submit = () => {
    if (form.processing) return;

    if (form.captcha_code.length !== 6) {
        notify.warning('Kode CAPTCHA Belum Lengkap', 'Masukkan tepat 6 karakter kode keamanan terlebih dahulu.');
        return;
    }

    form.post('/admin/login', {
        preserveScroll: true,
        onError: async (errors) => {
            const firstError =
                errors.captcha_code ||
                errors.email ||
                errors.password ||
                'Silakan periksa kembali kredensial dan kode keamanan Anda.';

            // Jika akun terkunci / rate-limited, tampilkan SweetAlert2 agar jelas
            if (
                firstError.toLowerCase().includes('dikunci') ||
                firstError.toLowerCase().includes('terlalu banyak') ||
                firstError.toLowerCase().includes('dinonaktifkan')
            ) {
                await alertError('Akses Dibatasi Sementara', firstError);
            } else {
                notify.error('Autentikasi Gagal', firstError);
            }

            // CAPTCHA bersifat single-use: otomatis ambil challenge baru setiap gagal login
            await refreshCaptcha(false);
        },
        onSuccess: () => {
            notify.success(
                'Otentikasi Berhasil',
                'Selamat datang di Panel Administrator BAPPERIDA Kabupaten Pringsewu.'
            );
        },
    });
};

onMounted(() => {
    requestAnimationFrame(() => {
        isFormMounted.value = true;
    });
    slideTimer = setInterval(nextSlide, 6500);
});

onUnmounted(() => {
    if (slideTimer) {
        clearInterval(slideTimer);
    }
});
</script>

<template>
    <Head title="Login Administrator - BAPPERIDA Kabupaten Pringsewu" />

    <div class="min-h-screen w-full grid grid-cols-1 lg:grid-cols-12 bg-white font-sans">
        <!-- LEFT PANEL: Full-Page Transparent Hero Slider -->
        <section class="relative hidden lg:flex lg:col-span-7 xl:col-span-7 flex-col justify-between overflow-hidden bg-[#024425] text-white select-none">
            <!-- Background Slides with Smooth Crossfade -->
            <div class="absolute inset-0">
                <div
                    v-for="(slide, idx) in heroSlides"
                    :key="slide.id"
                    :class="[
                        idx === currentSlideIndex ? 'opacity-100 scale-100' : 'opacity-0 scale-105',
                        'absolute inset-0 transition-all duration-1000 ease-out',
                    ]"
                >
                    <img
                        :src="slide.image"
                        :alt="slide.landmark"
                        class="w-full h-full object-cover"
                    />
                </div>
                <!-- Transparent Emerald Government Overlay -->
                <div class="absolute inset-0 bg-gradient-to-br from-[#024425]/90 via-[#024425]/72 to-[#006c3a]/70" />
                <div class="absolute inset-0 bg-gradient-to-t from-[#024425]/95 via-transparent to-[#024425]/45" />
            </div>

            <!-- Top Bar: Back Link -->
            <div class="relative z-10 flex items-center justify-between px-10 pt-8">
                <Link
                    href="/"
                    class="inline-flex items-center gap-2 text-xs font-semibold text-emerald-100/90 hover:text-white transition-colors group"
                >
                    <ArrowLeft class="w-4 h-4 group-hover:-translate-x-0.5 transition-transform" />
                    <span>Kembali ke Portal Publik</span>
                </Link>
            </div>

            <!-- Center Hero Welcome Content -->
            <div class="relative z-10 px-10 xl:px-14 my-auto max-w-2xl">
                <!-- Logo Kabupaten Pringsewu di atas teks -->
                <div class="mb-6 flex items-center gap-4">
                    <img
                        src="/images/logo_pringsewu.png"
                        alt="Logo Kabupaten Pringsewu"
                        class="w-16 h-20 object-contain drop-shadow-[0_6px_18px_rgba(0,0,0,0.35)]"
                    />
                    <div class="h-12 w-px bg-white/25" aria-hidden="true" />
                    <div>
                        <span class="block text-[11px] font-bold uppercase tracking-[0.2em] text-emerald-300">
                            Pemerintah Kabupaten Pringsewu
                        </span>
                        <span class="block text-sm font-semibold text-white/90 mt-0.5">
                            Badan Perencanaan Pembangunan, Riset & Inovasi Daerah
                        </span>
                    </div>
                </div>

                <h1 class="text-3xl xl:text-4xl font-extrabold text-white leading-[1.2] tracking-tight">
                    Selamat Datang di Sistem Informasi BAPPERIDA Kab. Pringsewu
                </h1>

                <p class="mt-4 text-sm xl:text-base text-emerald-50/85 leading-relaxed max-w-xl font-normal">
                    Sistem manajemen konten terpadu, publikasi dokumen perencanaan daerah, riset inovasi, serta pelaporan kinerja BAPPERIDA Kabupaten Pringsewu.
                </p>
            </div>

            <!-- Bottom Bar: Landmark Info & Slider Controls -->
            <div class="relative z-10 px-10 pb-8 flex items-center justify-between gap-4">
                <div class="flex items-center gap-3 min-w-0">
                    <MapPin class="w-4 h-4 text-emerald-300 shrink-0" />
                    <span class="w-px h-7 bg-white/20 shrink-0" aria-hidden="true" />
                    <div class="min-w-0">
                        <p class="text-xs font-bold text-white truncate">
                            {{ heroSlides[currentSlideIndex].landmark }}
                        </p>
                        <p class="text-[11px] text-emerald-100/75 truncate">
                            {{ heroSlides[currentSlideIndex].subtitle }}
                        </p>
                    </div>
                </div>

                <div class="flex items-center gap-2 shrink-0">
                    <div class="flex items-center gap-1.5 mr-2">
                        <button
                            v-for="(slide, idx) in heroSlides"
                            :key="slide.id"
                            type="button"
                            :aria-label="`Slide ${idx + 1}`"
                            :class="[
                                idx === currentSlideIndex
                                    ? 'w-7 bg-emerald-300'
                                    : 'w-2 bg-white/35 hover:bg-white/60',
                                'h-1.5 rounded-xs transition-all duration-300 cursor-pointer',
                            ]"
                            @click="currentSlideIndex = idx"
                        />
                    </div>
                    <button
                        type="button"
                        aria-label="Slide sebelumnya"
                        class="w-8 h-8 rounded-sm bg-white/10 hover:bg-white/20 border border-white/15 flex items-center justify-center text-white transition-colors cursor-pointer"
                        @click="prevSlide"
                    >
                        <ChevronLeft class="w-4 h-4" />
                    </button>
                    <button
                        type="button"
                        aria-label="Slide berikutnya"
                        class="w-8 h-8 rounded-sm bg-white/10 hover:bg-white/20 border border-white/15 flex items-center justify-center text-white transition-colors cursor-pointer"
                        @click="nextSlide"
                    >
                        <ChevronRight class="w-4 h-4" />
                    </button>
                </div>
            </div>
        </section>

        <!-- RIGHT PANEL: Full-Height Interactive Login Form -->
        <section class="lg:col-span-5 xl:col-span-5 min-h-screen flex flex-col justify-between bg-slate-50/70 px-6 sm:px-10 xl:px-14 py-8 relative">
            <!-- Top Mobile Header / Help Action -->
            <div class="flex items-center justify-between lg:justify-end">
                <div class="flex items-center gap-3 lg:hidden">
                    <img
                        src="/images/logo_pringsewu.png"
                        alt="Logo Kabupaten Pringsewu"
                        class="w-9 h-11 object-contain"
                    />
                    <div>
                        <span class="block text-sm font-extrabold text-[#024425] leading-tight">
                            BAPPERIDA
                        </span>
                        <span class="block text-[10px] font-semibold text-[#006c3a] uppercase tracking-wider">
                            Kabupaten Pringsewu
                        </span>
                    </div>
                </div>

                <button
                    type="button"
                    class="inline-flex items-center gap-1.5 text-xs font-semibold text-slate-500 hover:text-[#024425] transition-colors cursor-pointer"
                    @click="openHelpDialog"
                >
                    <HelpCircle class="w-3.5 h-3.5" />
                    <span>Bantuan</span>
                </button>
            </div>

            <!-- Main Form Container with Subtle Entrance Animation -->
            <div
                :class="[
                    isFormMounted ? 'opacity-100 translate-y-0' : 'opacity-0 translate-y-4',
                    'w-full max-w-md mx-auto my-8 transition-all duration-500 ease-out',
                ]"
            >
                <div class="mb-7">
                    <h2 class="text-2xl font-extrabold text-slate-900 tracking-tight">
                        Masuk Dengan Akun Anda
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-1.5 leading-relaxed">
                        Masukkan email, kata sandi, dan kode keamanan CAPTCHA untuk melanjutkan.
                    </p>
                </div>

                <form @submit.prevent="submit" class="space-y-4" novalidate>
                    <!-- Anti-bot Honeypot Field (hidden from humans) -->
                    <div class="absolute -left-[9999px] top-auto w-px h-px overflow-hidden" aria-hidden="true">
                        <label for="website_url">Website</label>
                        <input
                            id="website_url"
                            v-model="form.website_url"
                            type="text"
                            name="website_url"
                            tabindex="-1"
                            autocomplete="off"
                        />
                    </div>

                    <!-- Email Field -->
                    <div class="space-y-1.5">
                        <label for="email" class="block text-xs font-bold text-slate-700">
                            Alamat Email Kedinasan
                        </label>
                        <div class="relative group">
                            <div class="absolute inset-y-0 left-0 pl-3.5 flex items-center pointer-events-none text-slate-400 group-focus-within:text-[#006c3a] transition-colors">
                                <Mail class="w-4 h-4" />
                            </div>
                            <input
                                id="email"
                                v-model="form.email"
                                type="email"
                                required
                                autofocus
                                autocomplete="email"
                                :disabled="form.processing"
                                placeholder="admin@bapperida.pringsewukab.go.id"
                                :class="[
                                    form.errors.email
                                        ? 'border-rose-500 focus:border-rose-500 focus:ring-rose-500/20'
                                        : 'border-slate-300 hover:border-slate-400 focus:border-[#006c3a] focus:ring-[#006c3a]/15',
                                    'w-full pl-10 pr-4 py-2.5 rounded-md text-sm text-slate-900 bg-white border outline-none focus:ring-4 transition-all duration-150 disabled:bg-slate-100 disabled:text-slate-500',
                                ]"
                            />
                        </div>
                        <p v-if="form.errors.email" class="text-xs font-medium text-rose-600">
                            {{ form.errors.email }}
                        </p>
                    </div>

                    <!-- Password Field -->
                    <div class="space-y-1.5">
                        <label for="password" class="block text-xs font-bold text-slate-700">
                            Kata Sandi
                        </label>
                        <div class="relative group">
                            <div class="absolute inset-y-0 left-0 pl-3.5 flex items-center pointer-events-none text-slate-400 group-focus-within:text-[#006c3a] transition-colors">
                                <Lock class="w-4 h-4" />
                            </div>
                            <input
                                id="password"
                                v-model="form.password"
                                :type="showPassword ? 'text' : 'password'"
                                required
                                autocomplete="current-password"
                                :disabled="form.processing"
                                placeholder="Masukkan kata sandi"
                                :class="[
                                    form.errors.password
                                        ? 'border-rose-500 focus:border-rose-500 focus:ring-rose-500/20'
                                        : 'border-slate-300 hover:border-slate-400 focus:border-[#006c3a] focus:ring-[#006c3a]/15',
                                    'w-full pl-10 pr-10 py-2.5 rounded-md text-sm text-slate-900 bg-white border outline-none focus:ring-4 transition-all duration-150 disabled:bg-slate-100 disabled:text-slate-500',
                                ]"
                            />
                            <button
                                type="button"
                                :disabled="form.processing"
                                aria-label="Tampilkan atau sembunyikan kata sandi"
                                class="absolute inset-y-0 right-0 pr-3 flex items-center text-slate-400 hover:text-[#024425] transition-colors cursor-pointer"
                                @click="showPassword = !showPassword"
                            >
                                <component :is="showPassword ? EyeOff : Eye" class="w-4 h-4" />
                            </button>
                        </div>
                        <p v-if="form.errors.password" class="text-xs font-medium text-rose-600">
                            {{ form.errors.password }}
                        </p>
                    </div>

                    <!-- Server-Side Cryptographic CAPTCHA Block -->
                    <div class="space-y-2 pt-1">
                        <div class="flex items-center justify-between">
                            <label for="captcha_code" class="block text-xs font-bold text-slate-700">
                                Kode Keamanan (CAPTCHA)
                            </label>
                            <button
                                type="button"
                                :disabled="isRefreshingCaptcha || form.processing"
                                class="inline-flex items-center gap-1 text-[11px] font-semibold text-[#006c3a] hover:text-[#024425] transition-colors cursor-pointer disabled:opacity-50"
                                @click="refreshCaptcha(true)"
                            >
                                <RefreshCw :class="['w-3.5 h-3.5', isRefreshingCaptcha ? 'animate-spin' : '']" />
                                <span>Muat Ulang Kode</span>
                            </button>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-12 gap-2.5 items-stretch">
                            <!-- CAPTCHA SVG Display -->
                            <div class="sm:col-span-6 rounded-md border border-slate-300 bg-emerald-50/50 overflow-hidden flex items-center justify-center min-h-[48px] relative select-none">
                                <img
                                    :src="captchaImage"
                                    alt="Kode Keamanan CAPTCHA"
                                    class="w-full h-12 object-contain"
                                    draggable="false"
                                />
                                <div
                                    v-if="isRefreshingCaptcha"
                                    class="absolute inset-0 bg-white/75 flex items-center justify-center"
                                >
                                    <Loader2 class="w-4 h-4 text-[#024425] animate-spin" />
                                </div>
                            </div>

                            <!-- CAPTCHA Input -->
                            <div class="sm:col-span-6 relative group">
                                <div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none text-slate-400 group-focus-within:text-[#006c3a] transition-colors">
                                    <KeyRound class="w-4 h-4" />
                                </div>
                                <input
                                    id="captcha_code"
                                    :value="form.captcha_code"
                                    type="text"
                                    required
                                    maxlength="6"
                                    autocomplete="off"
                                    spellcheck="false"
                                    :disabled="form.processing"
                                    placeholder="6 KODE"
                                    :class="[
                                        form.errors.captcha_code
                                            ? 'border-rose-500 focus:border-rose-500 focus:ring-rose-500/20'
                                            : 'border-slate-300 hover:border-slate-400 focus:border-[#006c3a] focus:ring-[#006c3a]/15',
                                        'w-full h-12 pl-9 pr-3 rounded-md text-sm font-extrabold tracking-[0.25em] uppercase text-[#024425] bg-white border outline-none focus:ring-4 transition-all duration-150 disabled:bg-slate-100',
                                    ]"
                                    @input="handleCaptchaInput"
                                />
                            </div>
                        </div>

                        <p v-if="form.errors.captcha_code" class="text-xs font-medium text-rose-600">
                            {{ form.errors.captcha_code }}
                        </p>
                    </div>

                    <!-- Remember Session Login -->
                    <div class="flex items-center pt-1">
                        <label class="inline-flex items-center gap-2.5 cursor-pointer select-none group">
                            <input
                                v-model="form.remember"
                                type="checkbox"
                                :disabled="form.processing"
                                class="w-4 h-4 rounded-xs text-[#006c3a] border-slate-300 focus:ring-[#006c3a]/25 accent-[#024425] cursor-pointer"
                            />
                            <span class="text-xs font-semibold text-slate-700 group-hover:text-[#024425] transition-colors">
                                Simpan sesi login
                            </span>
                        </label>
                    </div>

                    <!-- Interactive Submit Button with Auto-Disable & Loading Icon -->
                    <button
                        type="submit"
                        :disabled="form.processing"
                        class="nav-gloss w-full mt-2 inline-flex items-center justify-center gap-2.5 py-3 px-5 rounded-md text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] active:scale-[0.99] disabled:bg-[#024425]/70 disabled:cursor-not-allowed transition-all duration-200 shadow-sm cursor-pointer"
                    >
                        <template v-if="form.processing">
                            <Loader2 class="w-4 h-4 animate-spin text-emerald-200" />
                            <span>Memverifikasi Keamanan...</span>
                        </template>
                        <template v-else>
                            <LogIn class="w-4 h-4" />
                            <span>Masuk</span>
                        </template>
                    </button>
                </form>

                <!-- Mobile Back Link -->
                <div class="mt-6 pt-5 border-t border-slate-200/80 flex items-center justify-between text-xs lg:hidden">
                    <Link href="/" class="inline-flex items-center gap-1.5 font-semibold text-[#006c3a] hover:text-[#024425]">
                        <ArrowLeft class="w-3.5 h-3.5" />
                        <span>Kembali ke Portal Publik</span>
                    </Link>
                </div>
            </div>

            <!-- Bottom Corner Copyright (Sinkron dari CMS Footer) -->
            <div class="pt-4 border-t border-slate-200/70 flex items-center justify-end text-[11px] text-slate-500">
                <span class="font-semibold text-[#024425] tracking-tight text-right">
                    {{ copyrightText }}
                </span>
            </div>
        </section>
    </div>
</template>
