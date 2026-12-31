<div align="center">

<img src="assets/carbon-icons/scales.svg" width="52" height="52" alt="IBM Carbon Scales" />&nbsp;&nbsp;&nbsp;<img src="assets/carbon-icons/watsonx-ai.svg" width="52" height="52" alt="IBM Carbon AI" />

# JullAssist — Asistente Jurídico Venezolano

**Asistente de Inteligencia Artificial Jurídica especializado en el ordenamiento legal de Venezuela**, diseñado para apoyar el trabajo diario de abogados, jueces, fiscales, defensores, consultores jurídicos y peritos forenses sobre un acervo normativo cerrado, verificado y auditable.

![IBM Carbon](https://img.shields.io/badge/Design_System-IBM_Carbon_v11-0f62fe?style=flat-square&logo=ibm&logoColor=white)
![IBM Granite](https://img.shields.io/badge/IA_100%25_IBM-Granite_%2B_Guardian-161616?style=flat-square&logo=ibm&logoColor=4589ff)
![Derecho Venezolano](https://img.shields.io/badge/Jurisdicción-Derecho_Venezolano-262626?style=flat-square)
![Cero Alucinación](https://img.shields.io/badge/Control-Anclaje_Normativo-42be65?style=flat-square)

</div>

---

> [!IMPORTANT]
> **Principio Rector de Asistencia Jurídica:** JullAssist acelera la investigación normativa, el contraste de disposiciones y la estructuración de dictámenes preliminares, pero **nunca decide ni sustituye el criterio jurídico humano** (Resolución CNJ n.° 332/2020).

---

## <img src="assets/carbon-icons/scales.svg" width="22" height="22" alt="Labor Jurídica" /> ¿Qué trabajo realiza este Asistente Jurídico?

<table>
  <thead>
    <tr>
      <th align="center" width="56">Icono</th>
      <th align="left" width="245">Área de Trabajo</th>
      <th align="left">Labor Jurídica que Ejecuta</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td align="center"><img src="assets/carbon-icons/search.svg" width="24" height="24" alt="Búsqueda Normativa" /></td>
      <td><strong>Investigación Normativa Anclada a la Ley</strong></td>
      <td>Responde consultas legales en español consultando directamente leyes, códigos, reglamentos y normativas venezolanas cargadas en su acervo cerrado. Entrega el fundamento literal citando instrumento legal, número exacto de artículo (incluyendo artículos coordinados), capítulo o título, página y Gaceta Oficial.</td>
    </tr>
    <tr>
      <td align="center"><img src="assets/carbon-icons/document.svg" width="24" height="24" alt="Dictámenes Preliminares" /></td>
      <td><strong>Dictámenes Preliminares y Silogismo Jurídico</strong></td>
      <td>Estructura análisis jurídicos con fundamentación principal literal, disposiciones concordantes en leyes conexas (constitucional, penal, procesal, civil, mercantil, laboral, administrativa, tributaria e informática) y silogismo jurídico (premisa mayor, subsunción y conclusión), estampando sello preventivo de <code>BORRADOR</code> en proyectos de decisión.</td>
    </tr>
    <tr>
      <td align="center"><img src="assets/carbon-icons/time.svg" width="24" height="24" alt="Control de Vigencia" /></td>
      <td><strong>Control de Vigencia Temporal (<em>Ratione Temporis</em>)</strong></td>
      <td>Distingue entre normativa <code>VIGENTE</code> y legislación <code>HISTÓRICA</code> o derogada, advirtiendo automáticamente cuando un fragmento contiene cláusulas de derogatoria, reforma parcial, nulidad o posible antinomia normativa antes de su aplicación a un caso.</td>
    </tr>
    <tr>
      <td align="center"><img src="assets/carbon-icons/security.svg" width="24" height="24" alt="Resguardo Ético y PII" /></td>
      <td><strong>Protección de Datos y Resguardo Ético-Forense</strong></td>
      <td>Detecta y resguarda datos personales sensibles presentes en escritos venezolanos (Cédulas de Identidad <code>V-</code>/<code>E-</code>, números de <code>RIF</code>, teléfonos y correos electrónicos) y bloquea cualquier instrucción destinada a fabricar normas, alterar evidencia o vulnerar la cadena de custodia.</td>
    </tr>
    <tr>
      <td align="center"><img src="assets/carbon-icons/folder.svg" width="24" height="24" alt="Expedientes y Trazabilidad" /></td>
      <td><strong>Expedientes y Cadena de Custodia Auditable</strong></td>
      <td>Organiza el estudio por cuadernos o expedientes jurídicos independientes con verificación de integridad documental, dejando constancia criptográfica inalterable de cada consulta, las fuentes legales consultadas y el dictamen preliminar emitido.</td>
    </tr>
    <tr>
      <td align="center"><img src="assets/carbon-icons/microphone.svg" width="24" height="24" alt="Consulta por Voz" /></td>
      <td><strong>Consulta Conversacional por Voz en Español</strong></td>
      <td>Ofrece un modo de consulta hablada para formular preguntas legales con la voz y escuchar síntesis normativas claras y directas, proyectando simultáneamente en pantalla los artículos exactos que las sustentan.</td>
    </tr>
  </tbody>
</table>

---

## <img src="assets/carbon-icons/watsonx-ai.svg" width="22" height="22" alt="Verificación Anti-Alucinación" /> Verificación Anti-Alucinación y Re-Anclaje Automático

Cada respuesta es auditada de forma independiente antes de mostrarse al profesional del Derecho para impedir citas falsas, artículos inexistentes o extrapolaciones fuera de la ley:

```mermaid
flowchart LR
    Q["Consulta Jurídica<br/>(Escrita o por Voz)"] --> G["Filtro Ético y PII<br/>(Cédula / RIF / Integridad)"]
    G --> B["Búsqueda en Leyes<br/>Venezolanas Verificadas"]
    B -->|Sin respaldo en la ley| A["Abstención Explícita<br/>Obligatoria"]
    B -->|Evidencia encontrada| R["Redacción Normativa<br/>+ Silogismo Jurídico"]
    R --> V["Auditoría Independiente<br/>de Artículos y Vigencia"]
    V -->|Cita sin respaldo| F["Sustitución Automática<br/>por Evidencia Literal"]
    V -->|Todo anclado| S["Semáforo de Confiabilidad"]
    F --> S

    style Q fill:#262626,stroke:#4589ff,color:#f4f4f4
    style G fill:#262626,stroke:#4589ff,color:#f4f4f4
    style B fill:#262626,stroke:#4589ff,color:#f4f4f4
    style A fill:#684e00,stroke:#f1c21b,color:#f4f4f4
    style R fill:#262626,stroke:#4589ff,color:#f4f4f4
    style V fill:#262626,stroke:#4589ff,color:#f4f4f4
    style F fill:#161616,stroke:#4589ff,color:#f4f4f4
    style S fill:#0e6027,stroke:#42be65,color:#f4f4f4
```

> [!NOTE]
> **Re-Anclaje Preventivo ante Errores:** Si durante la auditoría se detecta un número de artículo, Gaceta Oficial o afirmación de vigencia que no conste literalmente en los textos recuperados, el asistente **bloquea esa redacción y la sustituye automáticamente** por la transcripción literal verificada de la norma.

### Semáforo de Confiabilidad Jurídica

| Estado | Indicador | Significado Jurídico |
| :---: | :--- | :--- |
| <img src="assets/carbon-icons/checkmark--filled.svg" width="20" height="20" alt="Verde" /> | **Verde — Anclado** | Todos los artículos, Gacetas Oficiales y fragmentos citados existen literalmente en las normas recuperadas y respaldan lo afirmado. |
| <img src="assets/carbon-icons/warning--filled.svg" width="20" height="20" alt="Ámbar" /> | **Ámbar — Abstención / Vigencia** | No existe evidencia suficiente en el acervo legal (abstención explícita obligatoria) o la norma citada requiere revisión de vigencia temporal. |
| <img src="assets/carbon-icons/error--filled.svg" width="20" height="20" alt="Rojo" /> | **Rojo — Bloqueo / Sin Respaldo** | Consulta rechazada por vulnerar reglas de integridad probatoria o respuesta detenida por detectar una cita sin respaldo en los textos legales. |
