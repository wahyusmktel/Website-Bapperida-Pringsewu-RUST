import AuthController from './AuthController'
import DashboardController from './DashboardController'
import DocumentController from './DocumentController'
import NewsController from './NewsController'
import RegionalIndexController from './RegionalIndexController'
import SppgAuditAdminController from './SppgAuditAdminController'
const Admin = {
    AuthController: Object.assign(AuthController, AuthController),
DashboardController: Object.assign(DashboardController, DashboardController),
DocumentController: Object.assign(DocumentController, DocumentController),
NewsController: Object.assign(NewsController, NewsController),
RegionalIndexController: Object.assign(RegionalIndexController, RegionalIndexController),
SppgAuditAdminController: Object.assign(SppgAuditAdminController, SppgAuditAdminController),
}

export default Admin