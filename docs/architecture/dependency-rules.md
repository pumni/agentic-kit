# Dependency Rules

Agentic Kit không áp đặt architecture style lên project đích. Trong source của kit:

- `spec` và `policy` sở hữu canonical data models;
- `runner` chỉ thực thi structured argv và không phụ thuộc vendor adapter;
- `evidence` chỉ ghi machine facts và agent claims tách biệt;
- adapters phụ thuộc canonical specs, không adapter nào phụ thuộc adapter khác;
- `render` sở hữu generated-file safety và path containment;
- `migrate` chỉ đọc legacy input như dữ liệu, không source hoặc execute;
- optional packs được author một lần và chỉ adapter mới quyết định output path.

Circular module dependency, shell execution trong default runner, hoặc
vendor-specific field trong canonical policy đều là vi phạm.

Project sử dụng kit phải tự khai báo component ownership, dependency/trust
boundaries và generated artifacts thật của nó; kit không sinh Clean Architecture
template mặc định.
