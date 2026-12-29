import HomeController from './HomeController'
import ProfileController from './ProfileController'
import PublicDocumentController from './PublicDocumentController'
import PublicNewsController from './PublicNewsController'
import PublicAwardController from './PublicAwardController'
import PublicReportController from './PublicReportController'
import PublicServiceController from './PublicServiceController'
import SppgAuditPublicController from './SppgAuditPublicController'
const Public = {
    HomeController: Object.assign(HomeController, HomeController),
ProfileController: Object.assign(ProfileController, ProfileController),
PublicDocumentController: Object.assign(PublicDocumentController, PublicDocumentController),
PublicNewsController: Object.assign(PublicNewsController, PublicNewsController),
PublicAwardController: Object.assign(PublicAwardController, PublicAwardController),
PublicReportController: Object.assign(PublicReportController, PublicReportController),
PublicServiceController: Object.assign(PublicServiceController, PublicServiceController),
SppgAuditPublicController: Object.assign(SppgAuditPublicController, SppgAuditPublicController),
}

export default Public