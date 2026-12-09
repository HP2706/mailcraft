# Local links stay portable when the capture, reference and report folders move together.
def relative($from; $to):
  ($from | split("/") | map(select(length>0))) as $a |
  ($to | split("/") | map(select(length>0))) as $b |
  ([range(0;([$a,$b]|map(length)|min)) | select($a[.]!=$b[.])] | first // ([$a,$b]|map(length)|min)) as $shared |
  ([range($shared;($a|length)) | ".."] + ($b[$shared:] | map(@uri))) | join("/");
def url($dir; $file): (if $dir == "" then "" else $dir + "/" end) + ($file|@uri);
def link($uri; $label): "<a href=\"\($uri|@html)\">\($label|@html)</a>";
def figure($uri; $label):
  "<figure><a href=\"\($uri|@html)\"><img loading=\"lazy\" src=\"\($uri|@html)\" alt=\"\($label|@html)\"></a><figcaption>\($label|@html)</figcaption></figure>";
relative($report;$captures) as $cap |
relative($report;$references) as $ref |
"<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Outlook comparison</title><style>body{font:16px/1.5 system-ui,sans-serif;max-width:85rem;margin:2rem auto;padding:0 1rem}table{border-collapse:collapse;width:100%;text-align:left}th,td{padding:.45rem;border-bottom:1px solid #bbb}figure{margin:.5rem 0}img{max-width:100%;height:auto}.frames{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,24rem),1fr));gap:1rem}a{color:#125d9c}caption{text-align:left;font-weight:bold;font-size:1.3rem;margin:1rem 0}</style><main><h1>Outlook comparison</h1>",
"<p>\(.state_verified) of \(.inventoried) states verified · \(.paired) paired with a reference · \(.identical_rgb) pixel-identical</p>",
(.states[] | select(.visual=="compared") |
  "<section><h2>\(.surface|@html)</h2><p>\(if .pixels.identical_rgb then "Pixel-identical" else "Different pixels · \(.pixels.psnr_db) dB PSNR" end)" +
  (if .pixels.chrome then " · \(.pixels.chrome.matching_colors)/\(.pixels.chrome.color_count) sampled colors · \(.pixels.chrome.matching_boundaries)/\(.pixels.chrome.boundary_count) boundaries" else "" end) +
  "</p><div class=\"frames\">" + figure(url($ref;.id+".png");"Outlook reference") + figure(url($cap;.id+".png");"MailCraft capture") + figure(url("";.id+".diff.png");"Absolute RGB difference") + "</div></section>"),
"<table><caption>Interaction results</caption><thead><tr><th>Action</th><th>State check</th><th>Visual check</th><th>Evidence</th></tr></thead><tbody>",
(.states[] | "<tr><td>\(.surface|@html)</td><td>\(.state_check|gsub("_";" ")|@html)</td><td>\(.visual|gsub("_";" ")|@html)</td><td>" +
  (if .state_check=="passed" then link(url($cap;.id+".png");"Capture")+" · " else "" end) +
  (if (.state_check=="passed" or .state_check=="failed") then link(url($cap;.id+".log");"Transcript") else "—" end) +
  "</td></tr>"),
"</tbody></table></main></html>"
