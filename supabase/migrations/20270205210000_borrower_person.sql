-- P9.07 and P9.09 (R141: a late loan gets a reminder, then a ticket from logistics): the
-- borrower's page says whose account it is, so a ticket can be opened to them.

do $do$
declare
  was text := pg_get_functiondef('public.borrower_page(uuid)'::regprocedure);
  now_is text := replace(was, $a$'account', b.person is not null,$a$, $b$'account', b.person is not null, 'person', b.person,$b$);
begin
  if now_is = was then
    raise exception 'borrower_page isn''t as expected';
  end if;
  execute now_is;
end;
$do$;
