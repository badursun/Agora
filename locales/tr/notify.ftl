# Bildirim metinleri, alıcının dilinde üretilir. Sade sözcükler, iç terim yok.

notify-agent-blocked = { $agent } sizi bekliyor.
notify-agent-done = { $agent } işini bitirdi.
notify-approval-requested = { $agent } onayınızı istiyor.
notify-task-completed = Bir görev tamamlandı: { $task }.
notify-node-offline = { $machine } çevrimdışı oldu.
notify-budget-threshold = Harcamanız, bütçenizin %{ $percent } düzeyine ulaştı.
notify-update-available = Bir güncelleme var: { $version }.
notify-digest =
    { $count ->
        [one] Siz yokken 1 gelişme oldu.
       *[other] Siz yokken { $count } gelişme oldu.
    }

notify-pair-requested = { $count ->
    [one] Agora'nıza katılma isteği bekliyor. Numarayı karşılaştırıp yanıtlamak için Agora'yı açın.
   *[other] Agora'nıza { $count } katılma isteği bekliyor. Numaraları karşılaştırıp yanıtlamak için Agora'yı açın.
}
notify-title = Agora
notify-test = Agora bildirimleri çalışıyor.
notify-desktop-approvals =
    { $count ->
        [one] Bir istek onayınızı bekliyor.
       *[other] { $count } istek onayınızı bekliyor.
    }

# ADR-0193 (fork): makinenin Telegram botu, sahibine yazar. Düz metin.
telegram-question-head = { $machine } · { $project } · { $agent } soruyor:
telegram-question-task = Kart: { $task }
telegram-question-reason = Neden: { $reason }
telegram-question-foot = Cevaplamak için bu mesajı yanıtlayın.
telegram-answered = { $agent } ajanına iletildi.
telegram-answered-elsewhere = Agora'da cevaplandı.
telegram-withdrawn = Geri çekildi: ajanın artık cevaba ihtiyacı yok.
telegram-not-a-reply = Cevaplamak için bir sorunun mesajını yanıtlayın. Bu, açık bir soru değil.
telegram-not-delivered = Cevabınız iletilemedi. Agora'dan cevaplayın.
telegram-test = Bu bot { $machine } makinesine bağlı. Liderlerin soruları buraya gelecek.
