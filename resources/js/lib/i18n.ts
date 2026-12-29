import { ref } from 'vue';
import { router } from '@inertiajs/vue3';

export type AppLocale = 'id' | 'en';

export const activeLang = ref<AppLocale>('id');

const STORAGE_KEY = 'bapperida_lang';
const SCRIPT_ID = 'google-translate-script';
let isInitialized = false;
let scriptLoadingPromise: Promise<void> | null = null;

declare global {
    interface Window {
        google?: {
            translate?: {
                TranslateElement?: {
                    new (
                        options: {
                            pageLanguage: string;
                            includedLanguages?: string;
                            autoDisplay?: boolean;
                        },
                        elementId: string,
                    ): unknown;
                };
            };
        };
        googleTranslateElementInit?: () => void;
    }
}

function setGoogTransCookie(value: string | null) {
    const expires = value ? '' : '; expires=Thu, 01 Jan 1970 00:00:00 GMT';
    const cookieVal = value ?? '';
    const hostname = window.location.hostname;

    document.cookie = `googtrans=${cookieVal}${expires}; path=/`;

    if (hostname && hostname !== 'localhost' && !/^\d+\.\d+\.\d+\.\d+$/.test(hostname)) {
        document.cookie = `googtrans=${cookieVal}${expires}; path=/; domain=.${hostname}`;
        document.cookie = `googtrans=${cookieVal}${expires}; path=/; domain=${hostname}`;
    }
}

function getOrCreateContainer(): HTMLElement {
    let el = document.getElementById('google_translate_element');
    if (!el) {
        el = document.createElement('div');
        el.id = 'google_translate_element';
        el.className = 'notranslate';
        el.setAttribute('aria-hidden', 'true');
        el.style.cssText = 'position:fixed;width:0;height:0;overflow:hidden;opacity:0;pointer-events:none;z-index:-1;';
        document.body.appendChild(el);
    }
    return el;
}

function loadGoogleTranslate(): Promise<void> {
    if (window.google?.translate?.TranslateElement) {
        return Promise.resolve();
    }
    if (scriptLoadingPromise) {
        return scriptLoadingPromise;
    }

    getOrCreateContainer();

    scriptLoadingPromise = new Promise<void>((resolve, reject) => {
        window.googleTranslateElementInit = () => {
            try {
                if (window.google?.translate?.TranslateElement) {
                    new window.google.translate.TranslateElement(
                        {
                            pageLanguage: 'id',
                            includedLanguages: 'id,en',
                            autoDisplay: false,
                        },
                        'google_translate_element',
                    );
                }
                resolve();
            } catch (err) {
                reject(err);
            }
        };

        const existing = document.getElementById(SCRIPT_ID);
        if (existing) {
            return;
        }

        const script = document.createElement('script');
        script.id = SCRIPT_ID;
        script.src = 'https://translate.google.com/translate_a/element.js?cb=googleTranslateElementInit';
        script.async = true;
        script.onerror = () => {
            scriptLoadingPromise = null;
            reject(new Error('Failed to load Google Translate script'));
        };
        document.head.appendChild(script);
    });

    return scriptLoadingPromise;
}

function triggerGoogleCombo(lang: AppLocale, attempt = 0) {
    const combo = document.querySelector('.goog-te-combo') as HTMLSelectElement | null;
    if (combo) {
        if (combo.value !== lang) {
            combo.value = lang;
            combo.dispatchEvent(new Event('change', { bubbles: true }));
        }
        return;
    }

    if (attempt < 20) {
        window.setTimeout(() => triggerGoogleCombo(lang, attempt + 1), 150);
    }
}

/**
 * Restore untranslated original Bahasa Indonesia page cleanly.
 */
function clearTranslationAndReloadIfNeeded() {
    setGoogTransCookie(null);
    const hasTranslatedClasses =
        document.documentElement.classList.contains('translated-ltr') ||
        document.documentElement.classList.contains('translated-rtl');

    if (hasTranslatedClasses) {
        // Trigger reset via combo first if available, then reload to guarantee crisp original Vue text nodes
        const combo = document.querySelector('.goog-te-combo') as HTMLSelectElement | null;
        if (combo) {
            combo.value = '';
            combo.dispatchEvent(new Event('change', { bubbles: true }));
        }
        window.location.reload();
    }
}

/**
 * Switch entire portal language between Bahasa Indonesia (id) and English (en).
 */
export async function setLanguage(lang: AppLocale): Promise<void> {
    activeLang.value = lang;
    document.documentElement.lang = lang;

    try {
        localStorage.setItem(STORAGE_KEY, lang);
    } catch {
        // ignore storage restrictions
    }

    if (lang === 'en') {
        setGoogTransCookie('/id/en');
        try {
            await loadGoogleTranslate();
            triggerGoogleCombo('en');
        } catch {
            // Gracefully fall back to native chrome translations if offline / blocked
        }
    } else {
        clearTranslationAndReloadIfNeeded();
    }
}

/**
 * Initialize language state once on client mount and keep it synced across Inertia navigations.
 */
export function initLanguage(): void {
    if (isInitialized || typeof window === 'undefined') {
        return;
    }
    isInitialized = true;

    let saved: AppLocale = 'id';
    try {
        const stored = localStorage.getItem(STORAGE_KEY);
        if (stored === 'en' || stored === 'id') {
            saved = stored;
        } else if (document.cookie.includes('googtrans=/id/en')) {
            saved = 'en';
        }
    } catch {
        if (document.cookie.includes('googtrans=/id/en')) {
            saved = 'en';
        }
    }

    activeLang.value = saved;
    document.documentElement.lang = saved;

    if (saved === 'en') {
        setGoogTransCookie('/id/en');
        void loadGoogleTranslate()
            .then(() => triggerGoogleCombo('en'))
            .catch(() => {
                // ignore offline failure
            });
    }

    // Re-apply translation gently after Inertia SPA page transitions
    router.on('finish', () => {
        if (activeLang.value === 'en') {
            window.setTimeout(() => {
                setGoogTransCookie('/id/en');
                triggerGoogleCombo('en');
            }, 120);
        }
    });
}

/**
 * Lightweight inline translator helper for instant chrome/UI switching.
 */
export function t(idText: string, enText: string): string {
    return activeLang.value === 'en' ? enText : idText;
}
