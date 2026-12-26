// Isolated x64 Easy7 8.18.1 adapter. See easy7.sha256 for the exact ABI.
// The viewer passes commands over private pipes and never places login data
// on a command line. This process owns all SDK objects until it exits.
#define NOMINMAX
#include <algorithm>
#include <atomic>
#include <cstdint>
#include <cstdio>
#include <fcntl.h>
#include <io.h>
#include <map>
#include <mutex>
#include <string>
#include <string_view>
#include <windows.h>

// Toolhelp relies on Windows API types.
#include <tlhelp32.h>
#include <vector>
using namespace std;
using u32 = uint32_t;
static HANDLE input, output, job;
static mutex writer;
[[noreturn]] static void die() { ExitProcess(2); }
// Never pass vendor strings, paths or account information through diagnostics.
[[noreturn]] static void winfail() {
  ExitProcess(0xe1000000u | (GetLastError() & 0xffffffu));
}
static HMODULE library(const wchar_t *name) {
  HMODULE module = LoadLibraryW(name);
  if (!module)
    winfail();
  return module;
}
static void send_bytes(const void *p, DWORD n) {
  DWORD sent;
  if (n && (!WriteFile(output, p, n, &sent, nullptr) || sent != n))
    die();
}
static void reply(u32 type, u32 arg = 0, const char *p = nullptr, u32 n = 0,
                  const char *q = nullptr, u32 m = 0) {
  lock_guard<mutex> lock(writer);
  u32 h[] = {type, arg, n + m};
  send_bytes(h, sizeof h);
  send_bytes(p, n);
  send_bytes(q, m);
}
static atomic<bool> shutting_down(false);
static void diag(u32 code, const string &msg) {
  if (shutting_down.load())
    return;
  u32 n = u32(min<size_t>(msg.size(), 256));
  reply(6, code, msg.data(), n);
}
static void receive(void *p, DWORD n) {
  while (n) {
    DWORD count;
    if (!ReadFile(input, p, n, &count, nullptr) || !count)
      ExitProcess(0);
    p = (char *)p + count;
    n -= count;
  }
}
static u32 number() {
  u32 i;
  receive(&i, 4);
  return i;
}
static string field() {
  auto n = number();
  if (n > 8192)
    die();
  string s(n, '\0');
  receive(s.data(), n);
  return s;
}
template <class F> static F api(HMODULE lib, const char *name) {
  auto proc = GetProcAddress(lib, name);
  if (!proc)
    winfail();
  return reinterpret_cast<F>(proc);
}
template <class F> static F method(void *self, int index) {
  return reinterpret_cast<F>((*static_cast<void ***>(self))[index]);
}

// Borrowed views of MSVC release x64 objects. The SDK takes deep copies of
// strings, maps and JSON during each call. No STL object crosses allocators.
struct Str {
  union {
    char local[16];
    const char *ptr;
  };
  size_t len, cap;
  Str(const string &s = "")
      : local{}, len(s.size()), cap(max(len, size_t(15))) {
    if (len < 16)
      memcpy(local, s.data(), len);
    else
      ptr = s.data();
  }
  const char *data() const { return cap <= 15 ? local : ptr; }
  string read() const {
    if (len > 4194304 || len > cap)
      die();
    return {data(), len};
  }
};
struct Json {
  uint64_t tag;
  const void *value;
};
template <class T> struct Node {
  Node *left, *parent, *right;
  unsigned char black, nil, pad[6];
  Str key;
  T value;
};
template <class T> struct Tree {
  Node<T> *head;
  size_t count;
  const T *find(const string &key) const {
    auto p = head->parent;
    while (!p->nil) {
      auto k = p->key.read();
      if (k == key)
        return &p->value;
      p = key < k ? p->left : p->right;
    }
    return nullptr;
  }
};
using Fields = map<string, string>;
template <class T> struct Args {
  using N = Node<T>;
  Tree<T> view;
  N head{&head, &head, &head, 1, 1, {}, Str(""), T{}};
  vector<N> nodes;
  N *link(size_t l, size_t r, N *parent) {
    if (l == r)
      return &head;
    auto m = (l + r) / 2;
    N *p = &nodes[m];
    p->parent = parent;
    p->left = link(l, m, p);
    p->right = link(m + 1, r, p);
    return p;
  }
  template <class Convert>
  Args(const Fields &f, Convert convert) : view{&head, f.size()} {
    nodes.reserve(f.size());
    for (auto &[k, v] : f)
      nodes.push_back(
          {nullptr, nullptr, nullptr, 1, 0, {}, Str(k), convert(v)});
    if (!nodes.empty()) {
      head.left = &nodes.front();
      head.right = &nodes.back();
      head.parent = link(0, nodes.size(), &head);
    }
  }
};
using Params = Tree<Str>;
static_assert(sizeof(Str) == 32 && sizeof(Params) == 16 &&
              offsetof(Node<Str>, value) == 64);
static auto borrow = [](const string &s) { return Str(s); };
static HMODULE plugin;
// Easy7 8.18.1 P2PSDK_A.dll internal CLS_P2PAUser state (see easy7.sha256):
//   +0xbb7c8: CLS_P2PAUser * global instance
//   +0x6add0: CLS_P2PAUser::BindHostBasic(this, const Str &hostId, const Shared &host)
//   +0x7ef00: CLS_P2PAUser::SaveConnectInfo(this, int64_t connectId)
static char *sdk_user = nullptr;
static mutex conn_lock;
static map<int64_t, ULONGLONG> active_conns;
static bool parse_connect_id(const char *data, size_t len, int64_t &out) {
  string_view s(data, len);
  size_t pos = s.find("\"connectId\"");
  if (pos == string_view::npos)
    return false;
  pos += 11;
  while (pos < len && (s[pos] == ' ' || s[pos] == '\t'))
    ++pos;
  if (pos >= len || s[pos] != ':')
    return false;
  ++pos;
  while (pos < len && (s[pos] == ' ' || s[pos] == '\t'))
    ++pos;
  if (pos >= len || s[pos] < '0' || s[pos] > '9')
    return false;
  int64_t v = 0;
  while (pos < len && s[pos] >= '0' && s[pos] <= '9') {
    if (v > (INT64_MAX - 9) / 10)
      return false;
    v = v * 10 + (s[pos] - '0');
    ++pos;
  }
  if (pos < len && s[pos] != ',' && s[pos] != '}' && s[pos] != ' ' &&
      s[pos] != '\t' && s[pos] != '\r' && s[pos] != '\n')
    return false;
  out = v;
  return true;
}
// Keep P2PSDK_A's ThreadCheckStream watchdog alive for active streams.
// Because SetStreamCallback replaces CLS_P2PAUser::FunStreamCallback, we must
// periodically refresh SaveConnectInfo ourselves while frames arrive; otherwise
// ThreadCheckStream tears down live streams every ~9-15s.
static void touch_connection(const Str &meta) {
  int64_t id = -1;
  if (!sdk_user || !parse_connect_id(meta.data(), meta.len, id))
    return;
  auto now = GetTickCount64();
  lock_guard<mutex> lock(conn_lock);
  auto it = active_conns.find(id);
  if (it == active_conns.end() || now - it->second < 2000)
    return;
  it->second = now;
  reinterpret_cast<void (*)(void *, int64_t)>((char *)plugin + 0x7ef00)(
      sdk_user, id);
}
static void task(int op, const string &id, const Fields &f = {}) {
  vector<Str> strings;
  strings.reserve(f.size());
  Args<Json> args(f, [&](const string &s) {
    strings.emplace_back(s);
    return Json{3, &strings.back()};
  });
  api<void (*)(int, const Json &, const Str &)>(plugin, "ExecuteAsyncTask")(
      op, {1, &args.view}, Str(id));
  for (auto &s : strings)
    SecureZeroMemory(&s, sizeof s);
}

// MSVC std::function stores an inline target and a pointer to it at +56.
// Copy and move placement-construct the same stateless callback in the caller.
template <class F> struct Target {
  virtual Target *copy(void *where) { return new (where) Target; }
  virtual Target *move_to(void *where) { return copy(where); }
  virtual void call(const Str &, const int &, const Str &, const Params &);
  virtual const void *type() { die(); }
  virtual void destroy(bool) {}
  virtual const void *get() { return this; }
};
struct Control {};
template <>
void Target<Control>::call(const Str &id, const int &code, const Str &body,
                           const Params &fields);
static atomic<u32> drop_type_seen[256]{};
static atomic<u32> drop_hdr_seen(0);
struct Stream {
  virtual Stream *copy(void *where) { return new (where) Stream; }
  virtual Stream *move_to(void *where) { return copy(where); }
  virtual int call(const Str &meta, const int64_t &n, const char *const &data) {
    if (n <= 32 || n > 4194304 || !data || meta.len > 65536) {
      if (drop_hdr_seen.fetch_add(1) < 10) {
        int64_t conn = -1;
        parse_connect_id(meta.data(), meta.len, conn);
        diag(7, "drop_hdr n=" + to_string(n) +
                    " meta=" + to_string(meta.len) +
                    " conn=" + to_string(conn));
      }
      return 0;
    }
    unsigned char ftype = static_cast<unsigned char>(data[8]);
    u32 size;
    memcpy(&size, data + 20, 4);
    if (ftype != 0 && ftype != 1) {
      if (drop_type_seen[ftype].fetch_add(1) < 3) {
        int64_t conn = -1;
        parse_connect_id(meta.data(), meta.len, conn);
        diag(7, "drop_type t=" + to_string(unsigned(ftype)) +
                    " n=" + to_string(n) + " sz=" + to_string(size) +
                    " conn=" + to_string(conn));
      }
      return 0;
    }
    if (size && size <= n - 32) {
      // Refresh the SDK watchdog before synchronous stdout delivery so pipe
      // backpressure cannot cause ThreadCheckStream expiry.
      touch_connection(meta);
      reply(4, u32(meta.len), meta.data(), u32(meta.len), data + 32, size);
    } else if (drop_hdr_seen.fetch_add(1) < 10) {
      int64_t conn = -1;
      parse_connect_id(meta.data(), meta.len, conn);
      diag(7, "drop_sz t=" + to_string(unsigned(ftype)) +
                  " n=" + to_string(n) + " sz=" + to_string(size) +
                  " conn=" + to_string(conn));
    }
    return 0;
  }
  virtual const void *type() { die(); }
  virtual void destroy(bool) {}
  virtual const void *get() { return this; }
};
template <class F> struct Callback {
  F fn;
  char space[56 - sizeof(F)]{};
  F *target = &fn;
};
static atomic<bool> ready(false), logged(false), login_replied(false);
template <>
void Target<Control>::call(const Str &id, const int &code, const Str &body,
                           const Params &fields) {
  auto name = id.read();
  if (name == "probe") {
    ready = true;
    return;
  }
  const char *safe_name = "other";
  if (name == "init")
    safe_name = "init";
  else if (name == "login")
    safe_name = "login";
  else if (name == "list")
    safe_name = "list";
  else if (name == "logout")
    safe_name = "logout";
  else if (name == "shutdown")
    safe_name = "shutdown";
  diag(8, string("ctrl name=") + safe_name + " code=" + to_string(code) +
              " len=" + to_string(body.len));
  if (name == "login") {
    logged = code == 200;
    if (!login_replied.exchange(true)) {
      reply(1, code);
    } else if (code != 200 && !shutting_down.load()) {
      diag(9, "relogin_fail code=" + to_string(code));
      // Background re-login failed; exit so the viewer replaces this worker.
      TerminateJobObject(job, 4);
      ExitProcess(4);
    }
  }
  if (name == "list") {
    auto p = fields.find("devlist");
    if (!p)
      p = &body;
    if (p->len > 4194304 || (code && code != 200))
      reply(2, code);
    else
      reply(2, code, p->data(), u32(p->len));
  }
}

// HostBasic inherits enable_shared_from_this. One process-lifetime strong
// reference per host keeps its channels valid through asynchronous callbacks.
struct Owner {
  void *table = nullptr;
  LONG strong = 1, weak = 2;
};
struct Shared {
  void *object;
  Owner *owner;
};
struct Host {
  void **table;
  Shared self;
};
struct FeedEntry {
  void *ch;
  int id;
  string host;
  string cid;
  u32 quality;
};
static map<string, Host *> hosts;
static map<string, Shared> channels;
static map<u32, FeedEntry> feeds;
static void stop(u32 slot) {
  auto it = feeds.find(slot);
  if (it == feeds.end())
    return;
  auto feed = std::move(it->second);
  feeds.erase(it);
  {
    lock_guard<mutex> lock(conn_lock);
    active_conns.erase(feed.id);
  }
  auto t0 = GetTickCount64();
  method<void (*)(void *, int)>(feed.ch, 14)(feed.ch, feed.id);
  auto dt = GetTickCount64() - t0;
  diag(6, "stop slot=" + to_string(slot) + " conn=" + to_string(feed.id) +
              " ms=" + to_string(dt));
}
// Registration only. Camera playback requires an explicit play command.
static Host *prepareHost(const string &host) {
  if (!logged || host.empty())
    return nullptr;
  auto &h = hosts[host];
  if (!h) {
    h = api<Host *(*)(const Str &)>(plugin, "CreateHost")(Str(host));
    if (!h)
      return nullptr;
    if (h->self.owner)
      die();
    h->self = {h, new Owner};
    Fields init{{"iotId", host}, {"hostId", host}};
    method<void (*)(Host *, const Params &)>(h, 1)(
        h, Args<Str>(init, borrow).view);
    if (sdk_user) {
      reinterpret_cast<void (*)(void *, const Str &, const Shared &)>(
          (char *)plugin + 0x6add0)(sdk_user, Str(host), h->self);
    }
    method<void (*)(Host *)>(h, 4)(h);
  }
  return h;
}
static void play(u32 slot) {
  auto host = field(), cid = field();
  auto num = number(), quality = number();
  if (!logged || host.empty() || cid.empty() || num > 256 || quality > 1 ||
      !slot)
    die();
  auto t0 = GetTickCount64();
  stop(slot);
  // Stop any overlapping subscription on the same (host, channel), including
  // quality switches, before calling StartPlay so ChOneAEx/lvmedia does not
  // collide on the same camera iotId or reuse a mismatched connectId.
  for (auto it = feeds.begin(); it != feeds.end();) {
    if (it->second.host == host && it->second.cid == cid) {
      auto old = it->first;
      ++it;
      diag(1, "evict old=" + to_string(old) + " new=" + to_string(slot) +
                  " q=" + to_string(quality));
      stop(old);
      reply(3, old);
    } else {
      ++it;
    }
  }
  auto h = prepareHost(host);
  if (!h) {
    diag(2, "play_no_host slot=" + to_string(slot) + " sdk=" + to_string(num) +
                " q=" + to_string(quality) +
                " ms=" + to_string(GetTickCount64() - t0));
    reply(3, slot);
    return;
  }
  auto &ref = channels[host + '\0' + cid];
  int add_rc = 0;
  bool added = false;
  if (!ref.object) {
    auto get = method<Shared *(*)(Host *, Shared *, const Str &)>(h, 17);
    get(h, &ref, Str(cid));
    if (!ref.object) {
      Fields args{{"iotId", cid}, {"status", "1"}};
      added = true;
      add_rc = method<int (*)(Host *, int, const Str &, const Params &)>(h, 13)(
          h, num, Str(cid), Args<Str>(args, borrow).view);
      get(h, &ref, Str(cid));
    }
  }
  auto ch = ref.object;
  int32_t id = -1;
  if (!ch) {
    diag(3, "play_no_ch slot=" + to_string(slot) + " sdk=" + to_string(num) +
                " q=" + to_string(quality) + " added=" + to_string(added) +
                " add_rc=" + to_string(add_rc) +
                " ms=" + to_string(GetTickCount64() - t0));
    reply(3, slot);
    return;
  }
  {
    // IsVIPPanel=true matches Easy7 VIP panels and bypasses P2PSDK_A's
    // daily linkCount > linkCountMax (default 20) auto-stop limit.
    Fields args{
        {"ChannelId", cid},
        {"Type", to_string(quality)},
        {"IsVIPPanel", "true"},
    };
    id = method<int32_t (*)(void *, void *, const Params &)>(ch, 13)(
        ch, nullptr, Args<Str>(args, borrow).view);
  }
  auto dt = GetTickCount64() - t0;
  if (id < 0) {
    diag(4, "start_play_fail slot=" + to_string(slot) +
                " sdk=" + to_string(num) + " q=" + to_string(quality) +
                " rc=" + to_string(id) + " ms=" + to_string(dt));
    reply(3, slot);
    return;
  }
  {
    lock_guard<mutex> lock(conn_lock);
    // Start at 0 so the very first received frame refreshes SaveConnectInfo
    // immediately instead of skipping the first 2 seconds.
    active_conns[id] = 0;
  }
  feeds[slot] = {ch, id, std::move(host), std::move(cid), quality};
  diag(5, "start_play_ok slot=" + to_string(slot) + " conn=" + to_string(id) +
              " sdk=" + to_string(num) + " q=" + to_string(quality) +
              " ms=" + to_string(dt));
  u32 connection = u32(id);
  reply(3, slot, (char *)&connection, 4);
}

static void isolate() {
  job = CreateJobObjectW(nullptr, nullptr);
  JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits{};
  limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
  if (!job ||
      !SetInformationJobObject(job, JobObjectExtendedLimitInformation, &limits,
                               sizeof limits) ||
      !AssignProcessToJobObject(job, GetCurrentProcess()))
    winfail();
  // Vendor logging and child processes must not inherit the protocol pipes.
  input = GetStdHandle(STD_INPUT_HANDLE);
  output = GetStdHandle(STD_OUTPUT_HANDLE);
  if (!SetHandleInformation(input, HANDLE_FLAG_INHERIT, 0) ||
      !SetHandleInformation(output, HANDLE_FLAG_INHERIT, 0))
    winfail();
  for (auto &h : {&input, &output}) {
    HANDLE copy;
    if (!DuplicateHandle(GetCurrentProcess(), *h, GetCurrentProcess(), &copy, 0,
                         FALSE, DUPLICATE_SAME_ACCESS))
      winfail();
    *h = copy;
  }
  freopen("NUL", "w", stdout);
  freopen("NUL", "r", stdin);
  freopen("NUL", "w", stderr);
  SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
  if (!SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_APPLICATION_DIR |
                                LOAD_LIBRARY_SEARCH_SYSTEM32))
    winfail();
}
static HANDLE verified() {
  wchar_t dir[MAX_PATH];
  auto len = GetCurrentDirectoryW(MAX_PATH, dir);
  if (!len || len >= MAX_PATH)
    return nullptr;
  HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
  if (snap == INVALID_HANDLE_VALUE)
    return nullptr;
  PROCESSENTRY32W p{};
  p.dwSize = sizeof p;
  DWORD pid = 0;
  for (bool more = Process32FirstW(snap, &p); more;
       more = Process32NextW(snap, &p)) {
    if (p.th32ParentProcessID != GetCurrentProcessId() ||
        _wcsicmp(p.szExeFile, L"ChOneAEx.exe"))
      continue;
    HANDLE modules =
        CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, p.th32ProcessID);
    if (modules == INVALID_HANDLE_VALUE)
      continue;
    MODULEENTRY32W mod{};
    mod.dwSize = sizeof mod;
    unsigned matched = 0;
    for (bool m = Module32FirstW(modules, &mod); m;
         m = Module32NextW(modules, &mod)) {
      for (auto name : {L"ChOneAEx.exe", L"lvmedia.dll", L"lvrtmp.dll"}) {
        if (_wcsicmp(mod.szModule, name))
          continue;
        if (_wcsicmp(mod.szExePath, (wstring(dir) + L"\\" + name).c_str()))
          die();
        ++matched;
      }
    }
    CloseHandle(modules);
    if (matched == 3)
      pid = p.th32ProcessID;
  }
  CloseHandle(snap);
  return pid ? OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                           FALSE, pid)
             : nullptr;
}
static DWORD WINAPI watch_media_child(LPVOID param) {
  HANDLE child = static_cast<HANDLE>(param);
  WaitForSingleObject(child, INFINITE);
  DWORD code = 0;
  BOOL has_code = GetExitCodeProcess(child, &code);
  CloseHandle(child);
  if (!shutting_down.load()) {
    diag(10, string("media_child_exit code=") +
                 (has_code ? to_string(code) : "unknown"));
    // Exit immediately if the verified media child crashes or aborts so the
    // viewer replaces this worker and never uses an unverified respawn.
    TerminateJobObject(job, 3);
    ExitProcess(3);
  }
  return 0;
}
int main() {
  isolate();
  // NvParam resolves its database and worker dependencies at runtime.
  reply(5, 11);
  library(L"NvLog.dll");
  reply(5, 12);
  library(L"NvTaskPool.dll");
  reply(5, 13);
  library(L"NvRpc.dll");
  reply(5, 14);
  library(L"sqlite3.dll");
  reply(5, 15);
  library(L"NvDaoC.dll");
  reply(5, 1);
  auto p = library(L"NvParam.dll");
  reply(5, 2);
  plugin = library(L"P2PSDK_A.dll");
  reply(5, 3);
  api<void (*)()>(p, "Init")();
  if (!api<bool (*)()>(p, "IsInit")())
    die();
  reply(5, 4);
  auto set =
      api<void (*)(const Str &, const Str &, const Str &, bool, const Str &)>(
          p, "SetParam");
  auto get = api<Str (*)(const Str &, const Str &, const Str &)>(p, "GetParam");
  auto base = number();
  if (base < 40000 || base >= 60000)
    die();
  for (auto &[k, v] : Fields{{"AExClientName", "ChOneAEx"},
                             {"EasyServerIP", "127.0.0.1"},
                             {"EasyServerPort", to_string(base)},
                             {"EasyServerStreamPort", to_string(base + 1)},
                             {"AExServerPort", to_string(base + 2)}}) {
    set(Str("SystemConfig"), Str(k), Str(v), false, Str(""));
    if (get(Str("SystemConfig"), Str(k), Str("")).read() != v)
      die();
  }
  reply(5, 5);
  Callback<Target<Control>> cb;
  api<void (*)(const decltype(cb) &)>(plugin,
                                      "SetExecuteAsyncTaskCallBackFun")(cb);
  reply(5, 6);
  task(63, "init");
  reply(5, 7);
  for (int tick = 1; tick <= 400 && !ready; ++tick) {
    Sleep(50);
    if (!ready && tick % 40 == 20)
      task(17, "probe");
  }
  if (!ready)
    die();
  reply(5, 8);
  // The control callback can arrive before Windows finishes loading media.
  // Retry the same direct-only module checks, never accept an unverified child.
  HANDLE media_child = nullptr;
  for (int i = 0; i < 40 && !media_child; ++i) {
    media_child = verified();
    if (!media_child)
      Sleep(50);
  }
  if (!media_child)
    die();
  HANDLE watcher =
      CreateThread(nullptr, 0, watch_media_child, media_child, 0, nullptr);
  if (!watcher) {
    CloseHandle(media_child);
    winfail();
  }
  CloseHandle(watcher);
  reply(5, 9);
  // 8.18.1 stores its RPC server name immediately after the user vtable.
  auto user = *reinterpret_cast<char **>((char *)plugin + 0xbb7c8);
  if (!user)
    die();
  sdk_user = user;
  auto &server = *reinterpret_cast<Str *>(user + 8);
  if (server.len == 0 || server.len > 256)
    die();
  reply(5, 10);
  Callback<Stream> media;
  api<void (*)(const Str &, const decltype(media) &)>(
      library(L"NvRpc.dll"), "SetStreamCallback")(server, media);
  reply(0);
  for (;;) {
    switch (number()) {
    case 1: {
      Fields f;
      for (auto k : {"UserName", "PassWord", "CountryCode", "Url"})
        f[k] = field();
      f["LocalProxyLimit"] = "0";
      task(15, "login", f);
      SecureZeroMemory(f["PassWord"].data(), f["PassWord"].size());
      break;
    }
    case 2:
      task(17, "list");
      break;
    case 3:
      play(number());
      break;
    case 4:
      stop(number());
      break;
    case 6:
      prepareHost(field());
      break;
    case 5:
      shutting_down = true;
      while (!feeds.empty())
        stop(feeds.begin()->first);
      if (logged) {
        task(16, "logout");
        Sleep(350);
      }
      task(21, "shutdown");
      // Close only this private process tree after the SDK shutdown request.
      // Vendor DLL detach can otherwise wait forever on the media process.
      TerminateJobObject(job, 0);
      ExitProcess(0);
    default:
      die();
    }
  }
}
