import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../../../../wayfinder'
/**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/layanan',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\PublicServiceController::index
 * @see app/Http/Controllers/Public/PublicServiceController.php:21
 * @route '/layanan'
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
* @see \App\Http\Controllers\Public\PublicServiceController::submitDataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
export const submitDataRequest = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: submitDataRequest.url(options),
    method: 'post',
})

submitDataRequest.definition = {
    methods: ["post"],
    url: '/layanan/permohonan-data',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Public\PublicServiceController::submitDataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
submitDataRequest.url = (options?: RouteQueryOptions) => {
    return submitDataRequest.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicServiceController::submitDataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
submitDataRequest.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: submitDataRequest.url(options),
    method: 'post',
})

    /**
* @see \App\Http\Controllers\Public\PublicServiceController::submitDataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
    const submitDataRequestForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: submitDataRequest.url(options),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Public\PublicServiceController::submitDataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
        submitDataRequestForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: submitDataRequest.url(options),
            method: 'post',
        })
    
    submitDataRequest.form = submitDataRequestForm
/**
* @see \App\Http\Controllers\Public\PublicServiceController::submitSurvey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
export const submitSurvey = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: submitSurvey.url(options),
    method: 'post',
})

submitSurvey.definition = {
    methods: ["post"],
    url: '/layanan/survei-ikm',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Public\PublicServiceController::submitSurvey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
submitSurvey.url = (options?: RouteQueryOptions) => {
    return submitSurvey.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicServiceController::submitSurvey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
submitSurvey.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: submitSurvey.url(options),
    method: 'post',
})

    /**
* @see \App\Http\Controllers\Public\PublicServiceController::submitSurvey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
    const submitSurveyForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: submitSurvey.url(options),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Public\PublicServiceController::submitSurvey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
        submitSurveyForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: submitSurvey.url(options),
            method: 'post',
        })
    
    submitSurvey.form = submitSurveyForm
const PublicServiceController = { index, submitDataRequest, submitSurvey }

export default PublicServiceController