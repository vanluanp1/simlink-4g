use crate::{
    net::{self, Adapter},
    Result,
};
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::HANDLE,
    NetworkManagement::{IpHelper::*, WindowsFilteringPlatform::*},
    Networking::WinSock::AF_INET,
};
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    #[default]
    Default,
    Prefer,
    Only,
}
impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Default => "Mặc định",
            Self::Prefer => "Ưu tiên 4G",
            Self::Only => "Chỉ USB 4G",
        }
    }
}
#[derive(Default)]
pub struct Guard {
    pub mode: Mode,
    pub luid: u64,
    prior: Option<(u8, u32)>,
    engine: Option<Engine>,
}
fn code(c: u32) -> Result<()> {
    match c {
        0 => Ok(()),
        5 | 0x80070005 => {
            Err("Cần mở SimLink bằng Run as administrator để đổi chế độ mạng.".into())
        }
        _ => Err(format!("Windows từ chối thay đổi mạng (0x{c:08X}).")),
    }
}
fn entry(luid: u64) -> Result<MIB_IPINTERFACE_ROW> {
    unsafe {
        let mut row: MIB_IPINTERFACE_ROW = zeroed();
        InitializeIpInterfaceEntry(&mut row);
        row.Family = AF_INET;
        row.InterfaceLuid.Value = luid;
        code(GetIpInterfaceEntry(&mut row))?;
        row.SitePrefixLength = 0;
        Ok(row)
    }
}
struct Engine(HANDLE);
impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            FwpmEngineClose0(self.0);
        }
    }
}
// Filters belong to this dynamic session. Closing it also clears both filters on crash.
fn restrict(mut luid: u64, commit: bool) -> Result<Engine> {
    unsafe {
        let mut session: FWPM_SESSION0 = zeroed();
        session.flags = FWPM_SESSION_FLAG_DYNAMIC;
        let mut h = null_mut();
        code(FwpmEngineOpen0(null(), 10, null(), &session, &mut h))?;
        let e = Engine(h);
        code(FwpmTransactionBegin0(h, 0))?;
        let mut name = net::wide("SimLink USB only");
        for layer in [
            FWPM_LAYER_OUTBOUND_IPPACKET_V4,
            FWPM_LAYER_OUTBOUND_IPPACKET_V6,
        ] {
            let mut cond: [FWPM_FILTER_CONDITION0; 2] = zeroed();
            cond[0].fieldKey = FWPM_CONDITION_IP_LOCAL_INTERFACE;
            cond[0].matchType = FWP_MATCH_NOT_EQUAL;
            cond[0].conditionValue.r#type = FWP_UINT64;
            cond[0].conditionValue.Anonymous.uint64 = &mut luid;
            cond[1].fieldKey = FWPM_CONDITION_FLAGS;
            cond[1].matchType = FWP_MATCH_FLAGS_NONE_SET;
            cond[1].conditionValue.r#type = FWP_UINT32;
            cond[1].conditionValue.Anonymous.uint32 = FWP_CONDITION_FLAG_IS_LOOPBACK;
            let mut f: FWPM_FILTER0 = zeroed();
            f.displayData.name = name.as_mut_ptr();
            f.layerKey = layer;
            f.subLayerKey = FWPM_SUBLAYER_UNIVERSAL;
            f.numFilterConditions = 2;
            f.filterCondition = cond.as_mut_ptr();
            f.action.r#type = FWP_ACTION_BLOCK;
            let c = FwpmFilterAdd0(h, &f, null_mut(), null_mut());
            if c != 0 {
                FwpmTransactionAbort0(h);
                code(c)?;
            }
        }
        code(if commit {
            FwpmTransactionCommit0(h)
        } else {
            FwpmTransactionAbort0(h)
        })?;
        Ok(e)
    }
}
impl Guard {
    pub fn reset(&mut self) -> Result<()> {
        self.engine = None;
        self.mode = Mode::Default;
        if let Some((auto, metric)) = self.prior {
            let mut r = entry(self.luid)?;
            if r.Metric == 1 && r.UseAutomaticMetric == 0 {
                r.Metric = metric;
                r.UseAutomaticMetric = auto;
                code(unsafe { SetIpInterfaceEntry(&mut r) })?;
            }
            self.prior = None;
        }
        self.luid = 0;
        Ok(())
    }
    pub fn apply(&mut self, mode: Mode, card: &Adapter) -> Result<()> {
        if mode == Mode::Default {
            return self.reset();
        }
        if self.mode == mode && self.luid == card.luid {
            return Ok(());
        }
        let next = if mode == Mode::Only {
            Some(restrict(card.luid, true)?)
        } else {
            None
        };
        if self.luid != card.luid || self.prior.is_none() {
            self.reset()?;
            let mut r = entry(card.luid)?;
            let old = (r.UseAutomaticMetric, r.Metric);
            r.Metric = 1;
            r.UseAutomaticMetric = 0;
            code(unsafe { SetIpInterfaceEntry(&mut r) })?;
            self.prior = Some(old);
            self.luid = card.luid;
        }
        self.engine = next;
        self.mode = mode;
        Ok(())
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.reset();
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn read_adapter() {
        for a in crate::net::adapters() {
            assert!(super::entry(a.luid).is_ok())
        }
    }
    #[test]
    #[ignore = "requires administrator, transaction rolled back"]
    fn wfp_validation() {
        let a = crate::net::adapters().into_iter().next().unwrap();
        super::restrict(a.luid, false).map(drop).unwrap();
    }
}
