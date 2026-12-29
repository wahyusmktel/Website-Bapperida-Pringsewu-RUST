import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition } from './../../wayfinder'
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
* @see \App\Http\Controllers\Public\PublicServiceController::dataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
export const dataRequest = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: dataRequest.url(options),
    method: 'post',
})

dataRequest.definition = {
    methods: ["post"],
    url: '/layanan/permohonan-data',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Public\PublicServiceController::dataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
dataRequest.url = (options?: RouteQueryOptions) => {
    return dataRequest.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicServiceController::dataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
dataRequest.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: dataRequest.url(options),
    method: 'post',
})

    /**
* @see \App\Http\Controllers\Public\PublicServiceController::dataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
    const dataRequestForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: dataRequest.url(options),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Public\PublicServiceController::dataRequest
 * @see app/Http/Controllers/Public/PublicServiceController.php:41
 * @route '/layanan/permohonan-data'
 */
        dataRequestForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: dataRequest.url(options),
            method: 'post',
        })
    
    dataRequest.form = dataRequestForm
/**
* @see \App\Http\Controllers\Public\PublicServiceController::survey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
export const survey = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: survey.url(options),
    method: 'post',
})

survey.definition = {
    methods: ["post"],
    url: '/layanan/survei-ikm',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Public\PublicServiceController::survey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
survey.url = (options?: RouteQueryOptions) => {
    return survey.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\PublicServiceController::survey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
survey.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: survey.url(options),
    method: 'post',
})

    /**
* @see \App\Http\Controllers\Public\PublicServiceController::survey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
    const surveyForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: survey.url(options),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Public\PublicServiceController::survey
 * @see app/Http/Controllers/Public/PublicServiceController.php:89
 * @route '/layanan/survei-ikm'
 */
        surveyForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: survey.url(options),
            method: 'post',
        })
    
    survey.form = surveyForm
const services = {
    index: Object.assign(index, index),
dataRequest: Object.assign(dataRequest, dataRequest),
survey: Object.assign(survey, survey),
}

export default services