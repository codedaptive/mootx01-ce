// local_execution_eligibility/local_execution_admission.rs — the admission rule over the local
// observations.

use super::{DutyEligibility, LocalExecutionInput, LocalExecutionReport, LocalExecutionRequest,
    LocalLifecycleState, LocalPowerState, LocalThermalState};
use crate::preferred_worker::{DeviceExecutionMode, WorkerResourceClass};

pub fn local_execution_admission(input:Option<LocalExecutionInput>,request:LocalExecutionRequest,mode:DeviceExecutionMode)->LocalExecutionReport {
    let waiting=|reason|LocalExecutionReport {eligibility:DutyEligibility::WaitingResource,reason,maximum_sources:0};
    if request==LocalExecutionRequest::ForegroundSingleSource && mode!=DeviceExecutionMode::Local {
        return waiting("explicitLocalPreferenceRequired")
    }
    let max=if request==LocalExecutionRequest::ForegroundSingleSource {1}else{32};
    let Some(input)=input else {if request==LocalExecutionRequest::ForegroundSingleSource {return waiting("lifecycleUnknown")} return LocalExecutionReport {eligibility:DutyEligibility::Runnable,reason:"legacyHostAdmission",maximum_sources:max}};
    if matches!(input.thermal,LocalThermalState::Serious|LocalThermalState::Critical) {return waiting("thermalPressure")}
    if input.thermal==LocalThermalState::Unknown {return waiting("thermalUnknown")}
    if input.low_power_mode {return waiting("lowPowerMode")}
    if request==LocalExecutionRequest::ForegroundSingleSource && input.lifecycle!=LocalLifecycleState::Foreground {return waiting("foregroundRequired")}
    if input.resource_class==WorkerResourceClass::Mobile {
        if input.lifecycle!=LocalLifecycleState::Foreground {return waiting("mobileAppInactive")}
        if input.power==LocalPowerState::Unknown {return waiting("powerUnknown")}
        if request==LocalExecutionRequest::BackgroundBatch && input.power!=LocalPowerState::External {return waiting("externalPowerRequired")}
    }
    LocalExecutionReport {eligibility:DutyEligibility::Runnable,
        reason:if request==LocalExecutionRequest::ForegroundSingleSource {"explicitForegroundLocal"}else{"localResourcesAvailable"},maximum_sources:max}
}
