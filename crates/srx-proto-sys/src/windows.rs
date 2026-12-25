//! Windows Named Pipe peer credential and ownership probes.

use crate::{
    MAX_WINDOWS_ACL_ENTRIES, MAX_WINDOWS_SID_BYTES, OsPeerCred, OsSocketProbe, SysIpcError,
    WindowsAceEntry, WindowsAclSnapshot,
};
use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_SUCCESS, GetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, LocalFree,
    SetHandleInformation,
};
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_FILE_OBJECT};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACCESS_DENIED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION,
    AclSizeInformation, DACL_SECURITY_INFORMATION, GetAce, GetAclInformation, GetLengthSid,
    GetTokenInformation, IsValidSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::System::Pipes::GetNamedPipeClientProcessId;
use windows_sys::Win32::System::Threading::{
    OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Validates and adopts an inherited Windows anonymous worker pipe handle.
///
/// Rejects null and `INVALID_HANDLE_VALUE` handles, probes validity via
/// `GetHandleInformation`, clears `HANDLE_FLAG_INHERIT`, and wraps ownership.
pub fn adopt_inherited_worker_handle(raw_handle: u64) -> Result<OwnedHandle, SysIpcError> {
    if raw_handle == 0 || raw_handle == u64::MAX {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "worker handle must be non-null and valid",
        )));
    }
    let handle = raw_handle as usize as HANDLE;
    let mut flags: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: `handle` is non-null and `flags` is writable stack storage.
    let ok = unsafe { GetHandleInformation(handle, &mut flags) };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    #[allow(unsafe_code)]
    // SAFETY: `handle` was verified valid by `GetHandleInformation` above.
    let clear_ok = unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) };
    if clear_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    #[allow(unsafe_code)]
    // SAFETY: `handle` is verified valid and exclusively transferred to this worker process.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle as std::os::windows::io::RawHandle) })
}

/// Queries the Windows Named Pipe client PID and token user SID bytes.
pub fn query_windows_pipe_peer(handle: BorrowedHandle<'_>) -> Result<OsPeerCred, SysIpcError> {
    let mut pid: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: `handle` is a valid Named Pipe handle and `pid` is writable stack storage.
    let ok = unsafe { GetNamedPipeClientProcessId(handle.as_raw_handle() as HANDLE, &mut pid) };
    if ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    if pid == 0 {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "windows pipe client returned pid 0",
        )));
    }

    #[allow(unsafe_code)]
    // SAFETY: Opens a limited-query handle to the authenticated pipe client process.
    let proc_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if proc_handle.is_null() {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    let mut token: HANDLE = std::ptr::null_mut();
    #[allow(unsafe_code)]
    // SAFETY: `proc_handle` is valid and `token` receives an owned token handle on success.
    let tok_ok = unsafe { OpenProcessToken(proc_handle, TOKEN_QUERY, &mut token) };
    #[allow(unsafe_code)]
    // SAFETY: Closes the process handle opened above.
    unsafe {
        CloseHandle(proc_handle);
    }
    if tok_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    let mut needed: u32 = 0;
    #[allow(unsafe_code)]
    // SAFETY: First call queries required buffer size with a null buffer.
    unsafe {
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
    }
    const MAX_TOKEN_USER_BYTES: u32 = 64 * 1024;
    if (needed as usize) < std::mem::size_of::<TOKEN_USER>() || needed > MAX_TOKEN_USER_BYTES {
        let err = if needed > MAX_TOKEN_USER_BYTES {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "windows token user buffer exceeds cap",
            )
        } else {
            io::Error::last_os_error()
        };
        #[allow(unsafe_code)]
        // SAFETY: Closes the token handle opened above.
        unsafe {
            CloseHandle(token);
        }
        return Err(SysIpcError::Io(err));
    }
    let mut buf = vec![0usize; (needed as usize).div_ceil(std::mem::size_of::<usize>())];
    #[allow(unsafe_code)]
    // SAFETY: `buf` is word-aligned and allocated to at least `needed` bytes.
    let info_ok = unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            buf.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    };
    #[allow(unsafe_code)]
    // SAFETY: Closes the token handle opened above.
    unsafe {
        CloseHandle(token);
    }
    if info_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }

    #[allow(unsafe_code)]
    // SAFETY: `buf` is word-aligned and `GetTokenInformation(TokenUser)` initialized a `TOKEN_USER` header.
    let sid_ptr = unsafe { (*(buf.as_ptr().cast::<TOKEN_USER>())).User.Sid };
    #[allow(unsafe_code)]
    // SAFETY: Validates non-null SID pointer before reading its length.
    let sid_valid = !sid_ptr.is_null() && unsafe { IsValidSid(sid_ptr) } != 0;
    if !sid_valid {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid windows token user SID",
        )));
    }
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` passed `IsValidSid` inside `buf`.
    let sid_len = unsafe { GetLengthSid(sid_ptr) } as usize;
    let buf_start = buf.as_ptr() as usize;
    let buf_len_bytes = buf.len() * std::mem::size_of::<usize>();
    let init_len = (needed as usize).min(buf_len_bytes);
    let buf_end = buf_start.checked_add(init_len).ok_or_else(|| {
        SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "windows token user buffer bounds overflow",
        ))
    })?;
    let sid_addr = sid_ptr as usize;
    if sid_len == 0 || sid_addr < buf_start || sid_addr > buf_end || sid_len > buf_end - sid_addr {
        return Err(SysIpcError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid windows token user SID bounds",
        )));
    }
    let mut user_sid = vec![0u8; sid_len];
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` holds `sid_len` readable bytes inside `buf`.
    unsafe {
        std::ptr::copy_nonoverlapping(sid_ptr.cast::<u8>(), user_sid.as_mut_ptr(), sid_len);
    }

    Ok(OsPeerCred::Windows { pid, user_sid })
}

/// Probes Named Pipe ownership evidence for replay-safe handle checks.
pub fn probe_windows_pipe_owner(_handle: BorrowedHandle<'_>) -> Result<OsSocketProbe, SysIpcError> {
    Err(SysIpcError::Unsupported(
        "windows pipe owner SID probe lands in 0B",
    ))
}

struct LocalFreeGuard(PSECURITY_DESCRIPTOR);

impl Drop for LocalFreeGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            #[allow(unsafe_code)]
            // SAFETY: `self.0` was allocated by `GetSecurityInfo` and must be released with `LocalFree`.
            unsafe {
                LocalFree(self.0.cast());
            }
        }
    }
}

fn copy_validated_sid(sid_ptr: PSID) -> Result<Vec<u8>, SysIpcError> {
    #[allow(unsafe_code)]
    // SAFETY: Checks non-null before passing `sid_ptr` to `IsValidSid`.
    let valid = !sid_ptr.is_null() && unsafe { IsValidSid(sid_ptr) } != 0;
    if !valid {
        return Err(SysIpcError::InsecureWindowsAcl(
            "invalid Windows SID pointer".to_owned(),
        ));
    }
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` passed `IsValidSid`.
    let len = unsafe { GetLengthSid(sid_ptr) } as usize;
    if len == 0 || len > MAX_WINDOWS_SID_BYTES {
        return Err(SysIpcError::InsecureWindowsAcl(
            "Windows SID byte length out of range".to_owned(),
        ));
    }
    let mut out = vec![0u8; len];
    #[allow(unsafe_code)]
    // SAFETY: `sid_ptr` holds `len` readable bytes as confirmed by `IsValidSid` and `GetLengthSid`.
    unsafe {
        std::ptr::copy_nonoverlapping(sid_ptr.cast::<u8>(), out.as_mut_ptr(), len);
    }
    Ok(out)
}

/// Verifies that an open file or directory handle is owned by `SYSTEM` or `BUILTIN\Administrators`
/// and that its DACL grants no write, delete, or ACL-modification rights to non-admin principals.
pub fn verify_windows_admin_owned_handle(handle: BorrowedHandle<'_>) -> Result<(), SysIpcError> {
    let mut owner_sid: PSID = std::ptr::null_mut();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut sd_ptr: PSECURITY_DESCRIPTOR = std::ptr::null_mut();

    #[allow(unsafe_code)]
    // SAFETY: `handle` is a valid borrowed OS handle and output pointers reference writable stack slots.
    let status = unsafe {
        GetSecurityInfo(
            handle.as_raw_handle() as HANDLE,
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner_sid,
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut sd_ptr,
        )
    };
    let _guard = LocalFreeGuard(sd_ptr);
    if status != ERROR_SUCCESS {
        return Err(SysIpcError::Io(io::Error::from_raw_os_error(status as i32)));
    }

    let owner_bytes = copy_validated_sid(owner_sid)?;
    if dacl.is_null() {
        return crate::validate_windows_admin_acl(&WindowsAclSnapshot {
            owner_sid: owner_bytes,
            dacl_present: true,
            dacl_is_null: true,
            aces: Vec::new(),
        });
    }

    let mut size_info = ACL_SIZE_INFORMATION {
        AceCount: 0,
        AclBytesInUse: 0,
        AclBytesFree: 0,
    };
    #[allow(unsafe_code)]
    // SAFETY: `dacl` points inside `sd_ptr` and `size_info` is writable stack storage.
    let info_ok = unsafe {
        GetAclInformation(
            dacl,
            (&mut size_info as *mut ACL_SIZE_INFORMATION).cast::<c_void>(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    };
    if info_ok == 0 {
        return Err(SysIpcError::Io(io::Error::last_os_error()));
    }
    if size_info.AceCount as usize > MAX_WINDOWS_ACL_ENTRIES {
        return Err(SysIpcError::InsecureWindowsAcl(
            "DACL entry count exceeds limit".to_owned(),
        ));
    }

    let mut aces = Vec::with_capacity(size_info.AceCount as usize);
    for idx in 0..size_info.AceCount {
        let mut ace_ptr: *mut c_void = std::ptr::null_mut();
        #[allow(unsafe_code)]
        // SAFETY: `idx < size_info.AceCount` for valid `dacl` buffer inside `sd_ptr`.
        let ace_ok = unsafe { GetAce(dacl, idx, &mut ace_ptr) };
        if ace_ok == 0 || ace_ptr.is_null() {
            return Err(SysIpcError::Io(io::Error::last_os_error()));
        }
        #[allow(unsafe_code)]
        // SAFETY: Every Windows ACE begins with an `ACE_HEADER` within the `dacl` buffer.
        let ace_type = unsafe { (*(ace_ptr.cast::<ACE_HEADER>())).AceType };
        match ace_type {
            0 => {
                // ACCESS_ALLOWED_ACE_TYPE
                #[allow(unsafe_code)]
                // SAFETY: `ace_type == 0` identifies an `ACCESS_ALLOWED_ACE` structure.
                let (mask, sid_ptr) = unsafe {
                    let ace = ace_ptr.cast::<ACCESS_ALLOWED_ACE>();
                    (
                        (*ace).Mask,
                        std::ptr::addr_of!((*ace).SidStart).cast::<c_void>() as PSID,
                    )
                };
                aces.push(WindowsAceEntry {
                    is_allow: true,
                    access_mask: mask,
                    sid: copy_validated_sid(sid_ptr)?,
                });
            }
            1 => {
                // ACCESS_DENIED_ACE_TYPE
                #[allow(unsafe_code)]
                // SAFETY: `ace_type == 1` identifies an `ACCESS_DENIED_ACE` structure.
                let (mask, sid_ptr) = unsafe {
                    let ace = ace_ptr.cast::<ACCESS_DENIED_ACE>();
                    (
                        (*ace).Mask,
                        std::ptr::addr_of!((*ace).SidStart).cast::<c_void>() as PSID,
                    )
                };
                aces.push(WindowsAceEntry {
                    is_allow: false,
                    access_mask: mask,
                    sid: copy_validated_sid(sid_ptr)?,
                });
            }
            other => {
                return Err(SysIpcError::InsecureWindowsAcl(format!(
                    "unsupported Windows ACE type {other}"
                )));
            }
        }
    }

    crate::validate_windows_admin_acl(&WindowsAclSnapshot {
        owner_sid: owner_bytes,
        dacl_present: true,
        dacl_is_null: false,
        aces,
    })
}
