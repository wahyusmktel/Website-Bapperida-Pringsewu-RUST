import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/dokumen',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::index
 * @see app/Http/Controllers/Public/PublicDocumentController.php:19
 * @route '/dokumen'
 */
        indexForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    index.form = indexForm
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
export const perencanaan = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: perencanaan.url(options),
    method: 'get',
})

perencanaan.definition = {
    methods: ["get","head"],
    url: '/dokumen/perencanaan',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
perencanaan.url = (options?: RouteQueryOptions) => {
    return perencanaan.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
perencanaan.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: perencanaan.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
perencanaan.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: perencanaan.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
    const perencanaanForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: perencanaan.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
        perencanaanForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: perencanaan.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::perencanaan
 * @see app/Http/Controllers/Public/PublicDocumentController.php:76
 * @route '/dokumen/perencanaan'
 */
        perencanaanForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: perencanaan.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    perencanaan.form = perencanaanForm
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
export const kajian = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: kajian.url(options),
    method: 'get',
})

kajian.definition = {
    methods: ["get","head"],
    url: '/dokumen/kajian',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
kajian.url = (options?: RouteQueryOptions) => {
    return kajian.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
kajian.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: kajian.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
kajian.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: kajian.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
    const kajianForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: kajian.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
        kajianForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: kajian.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::kajian
 * @see app/Http/Controllers/Public/PublicDocumentController.php:91
 * @route '/dokumen/kajian'
 */
        kajianForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: kajian.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    kajian.form = kajianForm
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
export const analisis = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: analisis.url(options),
    method: 'get',
})

analisis.definition = {
    methods: ["get","head"],
    url: '/dokumen/analisis',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
analisis.url = (options?: RouteQueryOptions) => {
    return analisis.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
analisis.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: analisis.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
analisis.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: analisis.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
    const analisisForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: analisis.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
        analisisForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: analisis.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::analisis
 * @see app/Http/Controllers/Public/PublicDocumentController.php:106
 * @route '/dokumen/analisis'
 */
        analisisForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: analisis.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    analisis.form = analisisForm
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
export const download = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: download.url(args, options),
    method: 'get',
})

download.definition = {
    methods: ["get","head"],
    url: '/dokumen/{slug}/unduh',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
download.url = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { slug: args }
    }

    
    if (Array.isArray(args)) {
        args = {
                    slug: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        slug: args.slug,
                }

    return download.definition.url
            .replace('{slug}', parsedArgs.slug.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
download.get = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: download.url(args, options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
download.head = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: download.url(args, options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
    const downloadForm = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: download.url(args, options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
        downloadForm.get = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: download.url(args, options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicDocumentController::download
 * @see app/Http/Controllers/Public/PublicDocumentController.php:185
 * @route '/dokumen/{slug}/unduh'
 */
        downloadForm.head = (args: { slug: string | number } | [slug: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: download.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    download.form = downloadForm
const documents = {
    index: Object.assign(index, index),
perencanaan: Object.assign(perencanaan, perencanaan),
kajian: Object.assign(kajian, kajian),
analisis: Object.assign(analisis, analisis),
download: Object.assign(download, download),
}

export default documents