// Bản nháp bộ lọc và kết quả tìm của món đang xem. Chỉ gọi mạng khi người dùng bấm.
import { computed, onUnmounted, reactive, ref, shallowRef } from "vue";
import { api, type PriceListing, type PriceMode, type PriceResult, type QueryDraft } from "../../api";
import { changedSinceSearch, draftKey, estimate, waitSeconds } from "../../price";
import { rates, useRates } from "../../ratesStore";

const PAGE = 10;
export type Ask = "sending" | "sent" | "copied";

/** `find`: hàm tìm riêng thay cho kiểm giá theo món (bảng Chợ tự dựng draft, không có text món). */
export function usePrice(find?: (draft: QueryDraft) => Promise<PriceResult>) {
  useRates();
  const text = ref("");
  const mode = ref<PriceMode>("wide");
  const draft = ref<QueryDraft | null>(null);
  const draftErr = ref<string | null>(null);
  const result = shallowRef<PriceResult | null>(null);
  const listings = shallowRef<PriceListing[]>([]);
  const busy = ref(false);
  const moreBusy = ref(false);
  const err = ref<string | null>(null);
  const wait = ref(0);
  const sentKey = ref("");
  /** Số id đã lấy tin, cho "Xem thêm". */
  const fetched = ref(0);
  const asked = ref<Record<string, Ask>>({});
  const sending = ref(false);

  // Mỗi món một "đời": trả lời của món cũ bị bỏ.
  let gen = 0;
  let draftSeq = 0;
  let timer = 0;

  function fail(e: unknown) {
    err.value = String(e);
    const s = waitSeconds(err.value);
    window.clearInterval(timer);
    wait.value = s ?? 0;
    if (!s) return;
    timer = window.setInterval(() => {
      if (--wait.value <= 0) {
        window.clearInterval(timer);
        err.value = null;
      }
    }, 1000);
  }
  onUnmounted(() => window.clearInterval(timer));

  async function loadDraft() {
    const my = ++draftSeq;
    const keep = draft.value;
    draft.value = null;
    draftErr.value = null;
    if (!text.value) return;
    try {
      const d = await api.priceDraft(text.value, mode.value);
      if (my !== draftSeq) return;
      // Đổi Sát/Rộng/Base giữ nguyên thanh lọc đã chọn.
      if (keep) Object.assign(d, { status: keep.status, listed: keep.listed, priceCurrency: keep.priceCurrency });
      draft.value = d;
    } catch (e) {
      if (my === draftSeq) draftErr.value = String(e);
    }
  }

  /** Món mới; `t` rỗng = không tìm được giá (currency, lỗi đọc). */
  function reset(t: string) {
    gen++;
    text.value = t;
    draft.value = null;
    result.value = null;
    listings.value = [];
    busy.value = false;
    moreBusy.value = false;
    // Giới hạn tần suất áp cho mọi món: giữ đồng hồ đếm.
    if (!wait.value) err.value = null;
    sentKey.value = "";
    fetched.value = 0;
    asked.value = {};
    void loadDraft();
  }

  async function setMode(m: PriceMode) {
    if (mode.value === m) return;
    mode.value = m;
    await loadDraft();
  }

  async function search() {
    if (!draft.value || busy.value || wait.value) return;
    const my = gen;
    const sent: QueryDraft = JSON.parse(JSON.stringify(draft.value));
    const key = draftKey(sent, mode.value);
    busy.value = true;
    err.value = null;
    try {
      const r = await (find ? find(sent) : api.priceCheck(text.value, mode.value, sent));
      if (my !== gen) return;
      result.value = r;
      listings.value = r.listings;
      fetched.value = Math.min(PAGE, r.ids.length);
      sentKey.value = key;
      asked.value = {};
    } catch (e) {
      if (my !== gen) return;
      result.value = null;
      listings.value = [];
      sentKey.value = "";
      fail(e);
    } finally {
      if (my === gen) busy.value = false;
    }
  }

  async function more() {
    const r = result.value;
    if (!r || moreBusy.value || busy.value || wait.value) return;
    const ids = r.ids.slice(fetched.value, fetched.value + PAGE);
    if (!ids.length) return;
    const my = gen;
    moreBusy.value = true;
    err.value = null;
    try {
      const l = await api.priceMore(r.searchId, ids);
      if (my !== gen || result.value !== r) return;
      listings.value = [...listings.value, ...l];
      fetched.value += ids.length;
    } catch (e) {
      if (my === gen) fail(e);
    } finally {
      if (my === gen) moreBusy.value = false;
    }
  }

  /** Gửi whisper của tin đăng: đúng 1 dòng mỗi lần bấm. */
  async function ask(l: PriceListing) {
    if (!l.whisper || sending.value) return;
    const my = gen;
    sending.value = true;
    err.value = null;
    asked.value = { ...asked.value, [l.id]: "sending" };
    try {
      const r = await api.chatWhisperListing(l.whisper, { seller: l.seller, item: l.name || null, amount: l.amount, currency: l.currency });
      if (my === gen) asked.value = { ...asked.value, [l.id]: r.sent ? "sent" : "copied" };
    } catch (e) {
      if (my !== gen) return;
      delete asked.value[l.id];
      asked.value = { ...asked.value };
      fail(e);
    } finally {
      sending.value = false;
    }
  }

  /** Tính lại khi xem thêm tin hoặc có tỉ giá mới. */
  const est = computed(() => (result.value ? estimate(listings.value, result.value.total, rates.value) : null));
  const changed = computed(() => changedSinceSearch(sentKey.value, draft.value, mode.value));

  async function openMarket() {
    try {
      if (result.value && !changed.value) await api.openMarket(result.value.url);
      else if (draft.value) await api.openMarket(await api.tradeLink(draft.value));
      else await api.openMarket();
    } catch (e) {
      fail(e);
    }
  }

  return reactive({
    mode, draft, draftErr, result, listings, busy, moreBusy, err, wait, fetched, asked, sending, changed, est,
    reset, setMode, search, more, ask, openMarket, fail,
  });
}

export type Price = ReturnType<typeof usePrice>;
