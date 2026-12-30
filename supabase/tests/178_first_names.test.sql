-- What someone is called by, the same list as crates/ui/src/shared/names.rs.
begin;
create extension if not exists pgtap with schema extensions;

select plan(16);

select is(app.first_name(x.whole), x.first, coalesce(nullif(x.whole, ''), 'no name'))
  from (values
    ('Yasmine Kaci', 'Yasmine'), ('  Lina  Saadi', 'Lina'), ('Amina', 'Amina'), ('', ''),
    ('عبد الله عطية', 'عبد الله'), ('أمينة بلقاسم', 'أمينة'), ('نور الدين حمدي', 'نور الدين'),
    ('Abd El Kader Bouzid', 'Abd El Kader'), ('Abd Allah', 'Abd Allah'), ('Abd El', 'Abd El'),
    ('Abdallah Attia', 'Abdallah'), ('Nour El Dine Hamdi', 'Nour El Dine'),
    ('Salah Eddine Ziani', 'Salah Eddine'), ('Karim El Amrani', 'Karim')) x(whole, first);
select is(app.fill_result('Hello {first_name}', 'عبد الله عطية', null), 'Hello عبد الله', 'a result says it');
select matches(app.greet('Hello,', 'Abd El Kader Bouzid', 'en'), 'Abd El Kader', 'and an email greets with it');

select * from finish();
rollback;
