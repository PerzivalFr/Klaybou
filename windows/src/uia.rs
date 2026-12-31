use windows::core::{Interface, Result, BSTR, VARIANT};
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;

pub struct Uia { it: IUIAutomation, plain: IUIAutomationCacheRequest, deep: IUIAutomationCacheRequest }

#[derive(Clone)]
pub struct Node { pub it: IUIAutomationElement, pub name: String, pub class: String, pub enabled: bool, pub on: bool, pub value: String, pub kind: i32, pub rect: RECT }

pub struct Com(bool);

impl Com { pub fn start() -> Com { Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() }) } }

impl Drop for Com { fn drop(&mut self) { if self.0 { unsafe { CoUninitialize(); } } } }

fn read(it: IUIAutomationElement) -> Node {
    unsafe {
        let flag = |id| it.GetCachedPropertyValue(id).ok().and_then(|v| i32::try_from(&v).ok()).unwrap_or(0);
        Node {
            name: it.CachedName().map(|n| n.to_string()).unwrap_or_default(),
            class: it.CachedClassName().map(|n| n.to_string()).unwrap_or_default(),
            enabled: it.CachedIsEnabled().is_ok_and(|e| e.as_bool()),
            on: flag(UIA_ToggleToggleStatePropertyId) == 1,
            value: it.GetCachedPropertyValue(UIA_ValueValuePropertyId).ok().and_then(|v| BSTR::try_from(&v).ok()).map(|v| v.to_string()).unwrap_or_default(),
            kind: it.CachedControlType().map(|t| t.0).unwrap_or(0),
            rect: it.CachedBoundingRectangle().unwrap_or_default(),
            it,
        }
    }
}

impl Node {
    pub fn seen(&self) -> bool { self.rect.right > self.rect.left && self.rect.bottom > self.rect.top }
    pub fn middle(&self) -> (i32, i32) { ((self.rect.left + self.rect.right) / 2, (self.rect.top + self.rect.bottom) / 2) }
    pub fn write(&self, text: &str) -> Result<()> { unsafe { self.it.GetCurrentPattern(UIA_ValuePatternId)?.cast::<IUIAutomationValuePattern>()?.SetValue(&BSTR::from(text)) } }
    pub fn invoke(&self) -> Result<()> { unsafe { self.it.GetCurrentPattern(UIA_InvokePatternId)?.cast::<IUIAutomationInvokePattern>()?.Invoke() } }
    pub fn progress(&self) -> Option<f64> { unsafe { let p = self.it.GetCurrentPattern(UIA_RangeValuePatternId).ok()?.cast::<IUIAutomationRangeValuePattern>().ok()?; let most = p.CurrentMaximum().ok()?; (most > 0.0).then_some(p.CurrentValue().ok()? / most * 100.0) } }
    pub fn scroll_into_view(&self) { unsafe { if let Ok(p) = self.it.GetCurrentPattern(UIA_ScrollItemPatternId).and_then(|p| p.cast::<IUIAutomationScrollItemPattern>()) { let _ = p.ScrollIntoView(); } } }
}

impl Uia {
    pub fn new() -> Result<Uia> {
        unsafe {
            let it: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let request = |raw: bool| -> Result<IUIAutomationCacheRequest> {
                let r = it.CreateCacheRequest()?;
                for id in [UIA_NamePropertyId, UIA_ClassNamePropertyId, UIA_IsEnabledPropertyId, UIA_ControlTypePropertyId, UIA_BoundingRectanglePropertyId, UIA_ToggleToggleStatePropertyId, UIA_ValueValuePropertyId] { r.AddProperty(id)?; }
                if raw { r.SetTreeFilter(&it.RawViewCondition()?)?; }
                Ok(r)
            };
            let (plain, deep) = (request(false)?, request(true)?);
            Ok(Uia { it, plain, deep })
        }
    }

    pub fn window(&self, h: crate::win::Handle) -> Result<Node> { unsafe { Ok(read(self.it.ElementFromHandleBuildCache(crate::win::raw(h), &self.plain)?)) } }

    pub fn again(&self, node: &Node) -> Result<Node> { unsafe { Ok(read(node.it.BuildUpdatedCache(&self.plain)?)) } }

    pub fn same(&self, a: &Node, b: &Node) -> bool { unsafe { self.it.CompareElements(&a.it, &b.it).is_ok_and(|s| s.as_bool()) } }

    fn of(&self, kind: Option<UIA_CONTROLTYPE_ID>) -> Result<IUIAutomationCondition> { unsafe { match kind { Some(k) => self.it.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(k.0)), None => self.it.CreateTrueCondition() } } }

    pub fn all(&self, root: &Node, kind: Option<UIA_CONTROLTYPE_ID>, raw: bool) -> Result<Vec<Node>> {
        unsafe {
            let found = root.it.FindAllBuildCache(TreeScope_Descendants, &self.of(kind)?, if raw { &self.deep } else { &self.plain })?;
            (0..found.Length()?).map(|i| found.GetElement(i).map(read)).collect()
        }
    }

    pub fn has_children(&self, node: &Node) -> bool { unsafe { self.of(None).and_then(|c| node.it.FindFirstBuildCache(TreeScope_Children, &c, &self.deep)).is_ok() } }

    pub fn toggles(&self, root: &Node) -> Result<Vec<Node>> {
        unsafe {
            let found = root.it.FindAllBuildCache(TreeScope_Descendants, &self.it.CreatePropertyCondition(UIA_IsTogglePatternAvailablePropertyId, &VARIANT::from(true))?, &self.plain)?;
            let all: Result<Vec<Node>> = (0..found.Length()?).map(|i| found.GetElement(i).map(read)).collect();
            Ok(all?.into_iter().filter(|n| [UIA_ButtonControlTypeId.0, UIA_CheckBoxControlTypeId.0, UIA_RadioButtonControlTypeId.0].contains(&n.kind)).collect())
        }
    }

    pub fn first(&self, root: &Node, kind: UIA_CONTROLTYPE_ID, names: &[&str]) -> Option<Node> {
        unsafe {
            let named = names.iter().map(|n| self.it.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from(*n)).map(Some)).collect::<Result<Vec<_>>>().ok()?;
            let any = self.it.CreateOrConditionFromNativeArray(&named).ok()?;
            let both = self.it.CreateAndCondition(&self.of(Some(kind)).ok()?, &any).ok()?;
            root.it.FindFirstBuildCache(TreeScope_Descendants, &both, &self.plain).ok().map(read)
        }
    }

    pub fn classed(&self, root: &Node, part: &str) -> Result<Vec<Node>> {
        unsafe {
            let named = self.it.CreatePropertyConditionEx(UIA_ClassNamePropertyId, &VARIANT::from(part), PropertyConditionFlags_MatchSubstring)?;
            let found = root.it.FindAllBuildCache(TreeScope_Descendants, &named, &self.plain)?;
            (0..found.Length()?).map(|i| found.GetElement(i).map(read)).collect()
        }
    }

    pub fn above(&self, node: &Node) -> Option<Node> { unsafe { self.it.RawViewWalker().ok()?.GetParentElementBuildCache(&node.it, &self.plain).ok().map(read) } }

    pub fn reachable(&self, node: &Node, window: crate::win::Handle) -> bool {
        let Ok(node) = self.again(node) else { return false };
        if !node.seen() { return false; }
        let (x, y) = node.middle();
        let mut parent = self.above(&node);
        while let Some(p) = parent {
            let top = unsafe { p.it.CurrentNativeWindowHandle().is_ok_and(|h| h.0 as isize == window) };
            let clips = top || unsafe { p.it.GetCurrentPattern(UIA_ScrollPatternId).is_ok() };
            if clips && !(x >= p.rect.left && x <= p.rect.right && y >= p.rect.top && y <= p.rect.bottom) { return false; }
            if top { return true; }
            parent = self.above(&p);
        }
        true
    }
}
