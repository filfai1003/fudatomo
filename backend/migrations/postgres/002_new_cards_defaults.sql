-- Aggiorna i default delle nuove carte giornaliere per gli account che non li
-- hanno personalizzati: 5 per mazzo, grammatica 1 al giorno.
UPDATE user_settings
SET settings = REPLACE(
    REPLACE(
      REPLACE(settings, '"katakana":7', '"katakana":5'),
      '"vocabolario":20', '"vocabolario":5'),
    '"grammatica":3', '"grammatica":1')
WHERE settings LIKE '%"new_cards_per_day":{"hiragana":5,"katakana":7,"vocabolario":20,"grammatica":3}%';
