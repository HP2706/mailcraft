# RGB samples avoid mailbox text. Logical coordinate probes and runs were fixed
# from the sanitized reference before comparing any MailCraft renders.
def rgb($row;$x): $row[($x*3):($x*3+3)];
def close($x;$y): [$x, $y] | transpose | map((.[0]-.[1]) | fabs) | max <= 3;
def hits($row;$start;$end;$background;$equal):
  [range($start;$end) | select(close(rgb($row;.);$background)==$equal)];
def runs($xs):
  reduce $xs[] as $x ([]; if last[1]==$x then .[-1][1]=$x+1 else .+[[$x,$x+1]] end)
  | map(select(.[1]-.[0]>=4));
def span($row;$left;$right;$color): runs(hits($row;$left;$right;$color;true)) | max_by(.[1]-.[0]);
def metrics($rows):
  $rows[0] as $header | $rows[1] as $toolbar | $rows[2] as $edge | $rows[3] as $lower |
  rgb($header;300) as $h | rgb($header;600) as $s |
  rgb($toolbar;250) as $shell | rgb($edge;1100) as $reader |
  {
    colors:{header:$h,search:$s,shell:$shell,reader_edge:$reader},
    boundaries:{
      search_left:(if close($h;$s) then null else span($header;325;690;$s)[0] end),
      search_right:(if close($h;$s) then null else span($header;815;1190;$s)[1] end),
      list_top_run:(if close($reader;$shell) then null else span($edge;270;584;$reader) end),
      reader_top_run:(if close($reader;$shell) then null else span($edge;584;1512;$reader) end),
      list_bottom_run:(if close($reader;$shell) then null else span($lower;270;584;$reader) end),
      reader_bottom_run:(if close($reader;$shell) then null else span($lower;584;1512;$reader) end)
    }
  };
metrics(.[0]) as $ref | metrics(.[1]) as $candidate |
{unit:"logical points at 2x; scanline runs are [start,end)",
 scan_y:[26,53,104,940],reference:$ref,candidate:$candidate,
 matching_colors:([$ref.colors | to_entries[] | select(.value==$candidate.colors[.key])] | length),
 color_count:($ref.colors|length),
 matching_boundaries:([$ref.boundaries | to_entries[] | select(.value!=null and .value==$candidate.boundaries[.key])] | length),
 boundary_count:($ref.boundaries|length)}
